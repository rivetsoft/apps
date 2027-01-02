//! Rivet Notes' settings and the list of vaults, kept in `~/.config/rivet-notes/settings` as
//! plain `key=value` lines by `rivet_xdg::settings`, so keys this version doesn't know are kept.
//! Checks (screenshot runs) never save.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use rivet_look::live::Appearance;

/// The accent before a person picks one: Notes' own purple.
const ACCENT: [u8; 3] = [0x91, 0x41, 0xac];

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

/// How the sidebar lists notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Browse {
    Folders,
    Tags,
}

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-notes", words, reload, hold = NO_SAVE)]
pub struct Settings {
    /// Style, light or dark, the accent, following the desktop's colors and the text size.
    #[look(accent = ACCENT)]
    pub look: Appearance,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    #[ai]
    pub ai: rivet_tools::Switches,
    /// The keys of every action, with the person's own from the Keyboard page.
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    #[menubar]
    pub show_menubar: bool,
    /// The bar along the bottom: the vault, how many notes, the open note's words.
    #[key("show_statusbar", default = true)]
    pub show_statusbar: bool,
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    /// The sidebar's panels: which slot each is in, tabs, and the split.
    #[key("panels", with = panels)]
    pub layout: crate::layout::Layout,
    /// Show the frontmatter as editable properties above the text.
    #[key("show_properties", default = true)]
    pub show_properties: bool,
    /// Rivet's own icon kit, colored from the theme (else the desktop's icon theme).
    #[key("builtin_icons", default = rivet_look::icons::IconSet::default().is_rivet())]
    pub builtin_icons: bool,
    /// Font families (empty: the interface follows the desktop, the editor the interface,
    /// monospace the system's).
    #[key("ui_font")]
    pub ui_font: String,
    #[key("editor_font")]
    pub editor_font: String,
    #[key("mono_font")]
    pub mono_font: String,
    /// The editor's text size in points.
    #[key("editor_size", default = 15.0f32, range = 10.0..=28.0)]
    pub editor_size: f32,
    /// Live mode: Markdown shows rendered except on the line being edited (else plain
    /// Markdown with colors).
    #[key("edit_mode", with = edit_mode)]
    pub live_mode: bool,
    /// Line height as a multiple of the text size.
    #[key("line_spacing", default = 1.6f32, range = 1.1..=2.4)]
    pub line_spacing: f32,
    /// The note's text in a centered column (else the full width of the window), for notes
    /// without their own choice.
    #[key("note_width", with = width)]
    pub centered: bool,
    /// Notes whose width was chosen in Peek: the file, and whether it's centered.
    #[key("note_widths", with = note_widths)]
    pub note_widths: Vec<(PathBuf, bool)>,
    /// Peek, the panel on the right about the open note.
    #[key("show_peek")]
    pub show_peek: bool,
    /// The bar above a note's title showing where it is (vault › folders › file).
    #[key("show_breadcrumbs", default = true)]
    pub show_breadcrumbs: bool,
    /// Module: daily notes (Ctrl+D makes or opens today's note).
    #[key("daily_notes")]
    pub daily_notes: bool,
    /// Where daily notes live, inside the vault (empty: the top of the vault).
    #[key("daily_folder", default = "Daily".into(), with = folder)]
    pub daily_folder: String,
    /// The template new daily notes are made from: its name in the templates folder (empty: none).
    #[key("daily_template")]
    pub daily_template: String,
    /// Where templates live, inside the vault.
    #[key("templates_folder", default = crate::templates::FOLDER.into(), with = folder)]
    pub templates_folder: String,
    /// Where dropped files go, inside the vault.
    #[key("attachments_folder", default = "Attachments".into(), with = folder)]
    pub attachments_folder: String,
    /// Module: super todos — tasks tagged with one of `todo_tags` get details and the Todos page.
    #[key("super_todos")]
    pub super_todos: bool,
    /// Module: journal blocks — bullets as nodes that fold, move and zoom.
    #[key("journal_blocks")]
    pub journal_blocks: bool,
    /// The tags that make a task a super todo (without `#`).
    #[key("todo_tags", default = vec!["task".into()], with = tags)]
    pub todo_tags: Vec<String>,
    /// The Todos page as a board (columns by progress) rather than a list.
    #[key("todo_view", with = todo_view)]
    pub todo_board: bool,
    /// The Todos page in a centered column (its own width, apart from the notes').
    #[key("todo_width", with = todo_width)]
    pub todo_centered: bool,
    /// The vaults, most recently used first.
    #[key("vaults", with = rivet_app::settings::units)]
    pub vaults: Vec<PathBuf>,
    /// Folders (vault-relative) and tags folded up in the sidebar.
    #[key("collapsed", with = rivet_app::settings::units)]
    pub collapsed: Vec<String>,
    /// Notes asked once whether to add Riveting's memory folder as a vault.
    #[key("memories_offer", with = memories_offer)]
    pub memories_asked: bool,
    /// The Graph view: tags as nodes, notes without links, templates and daily notes shown.
    #[key("graph_tags")]
    pub graph_tags: bool,
    #[key("graph_orphans", default = true)]
    pub graph_orphans: bool,
    #[key("graph_templates")]
    pub graph_templates: bool,
    #[key("graph_daily", default = true)]
    pub graph_daily: bool,
    /// Nodes tinted by their top folder.
    #[key("graph_folder_colors")]
    pub graph_folder_colors: bool,
    /// How many links away the open note's graph reaches (1 or 2).
    #[key("graph_depth", default = 1, range = 1..=2)]
    pub graph_depth: usize,
    /// Headings in the theme's colors, a color for each level.
    #[key("colored_headings")]
    pub colored_headings: bool,
    /// Zen mode dims every paragraph but the one being written.
    #[key("zen_dim")]
    pub zen_dim: bool,
    /// Misspelled words underlined in the editor (when a dictionary is installed).
    #[key("spell_check", default = true)]
    pub spell_check: bool,
    /// The dictionary's language ("en_US"); empty for the system's.
    #[key("spell_lang")]
    pub spell_lang: String,
    /// Other apps' kinds of link ("zotero", "obsidian") the person said to always open from
    /// a note. Kept on this computer: what answers them differs from one to the next.
    #[key("link_apps", with = link_apps)]
    pub link_apps: Vec<String>,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    pub(crate) file: rivet_app::settings::File,
}

fn path() -> PathBuf {
    rivet_xdg::settings::path(Settings::PROGRAM)
}

/// The settings that follow the person to other computers when settings sync is on. Vaults,
/// the sidebar's panels, folded folders and notes' own widths stay on each computer.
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
            "show_menubar",
            "show_statusbar",
            "show_sidebar",
            "tags",
            "browse",
            "show_properties",
            "builtin_icons",
            "ui_font",
            "editor_font",
            "mono_font",
            "line_spacing",
            "editor_size",
            "tags_below",
            "note_width",
            "show_peek",
            "edit_mode",
            "show_breadcrumbs",
            "colored_headings",
            "zen_dim",
            "spell_check",
            "spell_lang",
            "daily_notes",
            "super_todos",
            "journal_blocks",
            "todo_view",
            "todo_width",
            "todo_tags",
            "daily_folder",
            "daily_template",
            "templates_folder",
            "attachments_folder",
            "ai_tools",
            "ai_tools_ask",
            "ai_tools_off",
            "graph_tags",
            "graph_orphans",
            "graph_templates",
            "graph_daily",
            "graph_folder_colors",
            "graph_depth",
        ],
    }
}

/// A choice of two kept as a word: true for the first, which is never the default.
macro_rules! word {
    ($name:ident, $yes:literal, $no:literal) => {
        mod $name {
            use rivet_app::settings::File;

            pub fn read(file: &File, key: &str) -> Option<bool> {
                file.get(key).map(|v| v == $yes)
            }

            pub fn write(on: &bool, file: &mut File, key: &str) {
                file.set(key, if *on { $yes } else { $no });
            }
        }
    };
}

word!(edit_mode, "live", "source");
word!(width, "centered", "full");
word!(todo_view, "board", "list");
word!(todo_width, "centered", "full");
word!(memories_offer, "asked", "");

/// The sidebar's panels and their split, which has a key of its own.
mod panels {
    use rivet_app::settings::File;

    use super::Browse;
    use crate::layout::Layout;

    pub fn read(file: &File, key: &str) -> Option<Layout> {
        // Older settings had two fixed arrangements instead.
        let mut layout = Layout::default();
        if file.get("browse") == Some("tags") {
            layout.show(Browse::Tags);
        }
        if file.flag("tags_below", false) {
            layout = Layout::stacked();
        }
        let split = file.value("split", layout.split).clamp(0.15, 0.85);
        if let Some(p) = file.get(key) {
            layout = Layout::from_text(p, split);
        }
        layout.split = split;
        Some(layout)
    }

    pub fn write(layout: &Layout, file: &mut File, key: &str) {
        file.set(key, layout.to_text());
        file.set("split", layout.split);
    }
}

/// Notes' own widths: each path after a `c` (centered) or an `f` (full).
mod note_widths {
    use std::path::PathBuf;

    use rivet_app::settings::{File, units};

    pub fn read(file: &File, key: &str) -> Option<Vec<(PathBuf, bool)>> {
        let all: Vec<String> = units::read(file, key)?;
        Some(
            all.iter()
                .filter_map(|e| match e.split_at_checked(1)? {
                    ("c", p) if !p.is_empty() => Some((PathBuf::from(p), true)),
                    ("f", p) if !p.is_empty() => Some((PathBuf::from(p), false)),
                    _ => None,
                })
                .collect(),
        )
    }

    pub fn write(widths: &[(PathBuf, bool)], file: &mut File, key: &str) {
        let all: Vec<String> = widths.iter().map(|(p, c)| format!("{}{}", if *c { 'c' } else { 'f' }, p.to_string_lossy())).collect();
        units::write(&all, file, key);
    }
}

/// A folder inside the vault, without slashes around it.
mod folder {
    use rivet_app::settings::File;

    pub fn read(file: &File, key: &str) -> Option<String> {
        Some(file.get(key)?.trim_matches('/').to_string())
    }

    pub fn write(folder: &str, file: &mut File, key: &str) {
        file.set(key, folder);
    }
}

/// Tags, with or without their `#`.
mod tags {
    pub use rivet_app::settings::commas::write;
    use rivet_app::settings::{File, commas};

    pub fn read(file: &File, key: &str) -> Option<Vec<String>> {
        let all: Vec<String> = commas::read(file, key)?;
        Some(all.iter().map(|t| t.trim_start_matches('#').to_string()).filter(|t| !t.is_empty()).collect())
    }
}

/// Kinds of link, in lower case.
mod link_apps {
    pub use rivet_app::settings::commas::write;
    use rivet_app::settings::{File, commas};

    pub fn read(file: &File, key: &str) -> Option<Vec<String>> {
        let all: Vec<String> = commas::read(file, key)?;
        Some(all.iter().map(|s| s.to_ascii_lowercase()).collect())
    }
}

impl Settings {
    /// This note's own width choice, if it has one.
    pub fn note_width(&self, note: &std::path::Path) -> Option<bool> {
        self.note_widths.iter().find(|(p, _)| p == note).map(|(_, c)| *c)
    }

    /// Whether this note's text is centered: its own choice, else the default.
    pub fn centered_for(&self, note: &std::path::Path) -> bool {
        self.note_width(note).unwrap_or(self.centered)
    }

    /// Give a note its own width (`None`: follow the default again).
    pub fn set_note_width(&mut self, note: &std::path::Path, centered: Option<bool>) {
        self.note_widths.retain(|(p, _)| p != note);
        if let Some(c) = centered {
            self.note_widths.push((note.to_path_buf(), c));
        }
    }

    /// A note or folder was renamed or moved: its notes keep their widths.
    pub fn moved(&mut self, from: &std::path::Path, to: &std::path::Path) {
        for (p, _) in &mut self.note_widths {
            if let Ok(rest) = p.strip_prefix(from) {
                *p = if rest.as_os_str().is_empty() { to.to_path_buf() } else { to.join(rest) };
            }
        }
    }

    /// Make this vault the current one (first in the list).
    pub fn use_vault(&mut self, p: PathBuf) {
        self.vaults.retain(|v| *v != p);
        self.vaults.insert(0, p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn note_widths_override_and_follow_moves() {
        let mut s = Settings { centered: false, ..Default::default() };
        let a = Path::new("/v/Projects/a.md");
        assert!(!s.centered_for(a));
        s.set_note_width(a, Some(true));
        assert!(s.centered_for(a));
        assert!(!s.centered_for(Path::new("/v/b.md")), "other notes keep the default");
        s.moved(Path::new("/v/Projects"), Path::new("/v/Work"));
        assert_eq!(s.note_width(Path::new("/v/Work/a.md")), Some(true));
        s.set_note_width(Path::new("/v/Work/a.md"), None);
        assert!(s.note_widths.is_empty());
    }

    #[test]
    fn an_old_file_reads_as_it_did() {
        let f = rivet_xdg::settings::Settings::parse("theme=dark\nshow_menubar=true\npanels=folders+!tags\nsplit=0.6\ntodo_tags=#task, next\ndaily_folder=/Journal/\nvaults=/a\u{1f}/b\nmemories_offer=asked\nedit_mode=live\n");
        let s = Settings::from_file(f);
        assert_eq!(s.look.mode, rivet_look::theme::Mode::Dark);
        assert_eq!(s.look.accent, ACCENT);
        assert!(s.show_menubar && s.live_mode && s.memories_asked);
        assert_eq!(s.layout.split, 0.6);
        assert_eq!(s.todo_tags, vec!["task".to_string(), "next".to_string()]);
        assert_eq!(s.daily_folder, "Journal");
        assert_eq!(s.vaults, vec![PathBuf::from("/a"), PathBuf::from("/b")]);
        let d = Settings::default();
        assert_eq!(d.todo_tags, vec!["task".to_string()]);
        assert_eq!(d.daily_folder, "Daily");
    }
}
