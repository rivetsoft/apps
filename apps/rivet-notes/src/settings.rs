//! Rivet Notes' settings and the list of vaults, kept in `~/.config/rivet-notes/settings` as
//! plain `key=value` lines by `rivet_xdg::settings`, so keys this version doesn't know are kept.
//! Checks (screenshot runs) never save.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::live::Appearance;

pub const PROGRAM: &str = "rivet-notes";

/// The accent before a person picks one: Notes' own purple.
const ACCENT: [u8; 3] = [0x91, 0x41, 0xac];

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

/// How the sidebar lists notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Browse {
    Folders,
    Tags,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Style, light or dark, the accent, following the desktop's colors and the text size.
    pub look: Appearance,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    pub ai: rivet_tools::Switches,
    /// The keys of every action, with the person's own from the Keyboard page.
    pub keys: rivet_look::keys::Keymap,
    pub show_menubar: bool,
    /// The bar along the bottom: the vault, how many notes, the open note's words.
    pub show_statusbar: bool,
    pub show_sidebar: bool,
    /// The sidebar's panels: which slot each is in, tabs, and the split.
    pub layout: crate::layout::Layout,
    /// Show the frontmatter as editable properties above the text.
    pub show_properties: bool,
    /// Rivet's own icon kit, colored from the theme (else the desktop's icon theme).
    pub builtin_icons: bool,
    /// Font families (empty: the interface follows the desktop, the editor the interface,
    /// monospace the system's).
    pub ui_font: String,
    pub editor_font: String,
    pub mono_font: String,
    /// The editor's text size in points.
    pub editor_size: f32,
    /// Live mode: Markdown shows rendered except on the line being edited (else plain
    /// Markdown with colors).
    pub live_mode: bool,
    /// Line height as a multiple of the text size.
    pub line_spacing: f32,
    /// The note's text in a centered column (else the full width of the window), for notes
    /// without their own choice.
    pub centered: bool,
    /// Notes whose width was chosen in Peek: the file, and whether it's centered.
    pub note_widths: Vec<(PathBuf, bool)>,
    /// Peek, the panel on the right about the open note.
    pub show_peek: bool,
    /// The bar above a note's title showing where it is (vault › folders › file).
    pub show_breadcrumbs: bool,
    /// Module: daily notes (Ctrl+D makes or opens today's note).
    pub daily_notes: bool,
    /// Where daily notes live, inside the vault (empty: the top of the vault).
    pub daily_folder: String,
    /// The template new daily notes are made from: its name in the templates folder (empty: none).
    pub daily_template: String,
    /// Where templates live, inside the vault.
    pub templates_folder: String,
    /// Where dropped files go, inside the vault.
    pub attachments_folder: String,
    /// Module: super todos — tasks tagged with one of `todo_tags` get details and the Todos page.
    pub super_todos: bool,
    /// Module (alpha): journal blocks — bullets as nodes that fold, move and zoom.
    pub journal_blocks: bool,
    /// The tags that make a task a super todo (without `#`).
    pub todo_tags: Vec<String>,
    /// The Todos page as a board (columns by progress) rather than a list.
    pub todo_board: bool,
    /// The Todos page in a centered column (its own width, apart from the notes').
    pub todo_centered: bool,
    /// The vaults, most recently used first.
    pub vaults: Vec<PathBuf>,
    /// Folders (vault-relative) and tags folded up in the sidebar.
    pub collapsed: Vec<String>,
    /// Notes asked once whether to add Riveting's memory folder as a vault.
    pub memories_asked: bool,
    /// The Graph view: tags as nodes, notes without links, templates and daily notes shown.
    pub graph_tags: bool,
    pub graph_orphans: bool,
    pub graph_templates: bool,
    pub graph_daily: bool,
    /// Nodes tinted by their top folder.
    pub graph_folder_colors: bool,
    /// How many links away the open note's graph reaches (1 or 2).
    pub graph_depth: usize,
    /// Headings in the theme's colors, a color for each level.
    pub colored_headings: bool,
    /// Zen mode dims every paragraph but the one being written.
    pub zen_dim: bool,
    /// Misspelled words underlined in the editor (when a dictionary is installed).
    pub spell_check: bool,
    /// The dictionary's language ("en_US"); empty for the system's.
    pub spell_lang: String,
    /// Other apps' kinds of link ("zotero", "obsidian") the person said to always open from
    /// a note. Kept on this computer: what answers them differs from one to the next.
    pub link_apps: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::from_file(&rivet_xdg::settings::Settings::default())
    }
}

fn path() -> PathBuf {
    rivet_xdg::settings::path(PROGRAM)
}

/// The settings that follow the person to other computers when settings sync is on. Vaults,
/// the sidebar's panels, folded folders and notes' own widths stay on each computer.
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
        let list = |key: &str| -> Vec<String> { f.get(key).unwrap_or("").split(SEP).filter(|x| !x.is_empty()).map(str::to_string).collect() };
        // The sidebar's panels; older settings had two fixed arrangements instead.
        let mut layout = crate::layout::Layout::default();
        if f.get("browse") == Some("tags") {
            layout.show(Browse::Tags);
        }
        if f.flag("tags_below", false) {
            layout = crate::layout::Layout::stacked();
        }
        let split = f.value("split", layout.split).clamp(0.15, 0.85);
        if let Some(p) = f.get("panels") {
            layout = crate::layout::Layout::from_text(p, split);
        }
        layout.split = split;
        Settings {
            look,
            ai: rivet_tools::Switches::from_file(f),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, f),
            show_menubar: rivet_menu::bar::shown(f.get(rivet_menu::bar::KEY), PROGRAM),
            show_statusbar: f.flag("show_statusbar", true),
            show_sidebar: f.flag("show_sidebar", true),
            layout,
            show_properties: f.flag("show_properties", true),
            builtin_icons: f.flag("builtin_icons", rivet_look::icons::IconSet::default().is_rivet()),
            ui_font: f.text_or("ui_font", ""),
            editor_font: f.text_or("editor_font", ""),
            mono_font: f.text_or("mono_font", ""),
            editor_size: f.value("editor_size", 15.0f32).clamp(10.0, 28.0),
            line_spacing: f.value("line_spacing", 1.6f32).clamp(1.1, 2.4),
            live_mode: f.get("edit_mode") == Some("live"),
            centered: f.get("note_width") == Some("centered"),
            note_widths: list("note_widths")
                .iter()
                .filter_map(|e| match e.split_at_checked(1)? {
                    ("c", p) if !p.is_empty() => Some((PathBuf::from(p), true)),
                    ("f", p) if !p.is_empty() => Some((PathBuf::from(p), false)),
                    _ => None,
                })
                .collect(),
            show_peek: f.flag("show_peek", false),
            show_breadcrumbs: f.flag("show_breadcrumbs", true),
            daily_notes: f.flag("daily_notes", false),
            daily_folder: f.text_or("daily_folder", "Daily").trim_matches('/').to_string(),
            daily_template: f.text_or("daily_template", ""),
            templates_folder: f.text_or("templates_folder", crate::templates::FOLDER).trim_matches('/').to_string(),
            attachments_folder: f.text_or("attachments_folder", "Attachments").trim_matches('/').to_string(),
            super_todos: f.flag("super_todos", false),
            journal_blocks: f.flag("journal_blocks", false),
            todo_tags: match f.get("todo_tags") {
                Some(v) => v.split(',').map(|t| t.trim().trim_start_matches('#').to_string()).filter(|t| !t.is_empty()).collect(),
                None => vec!["task".into()],
            },
            todo_board: f.get("todo_view") == Some("board"),
            todo_centered: f.get("todo_width") == Some("centered"),
            vaults: list("vaults").into_iter().map(PathBuf::from).collect(),
            collapsed: list("collapsed"),
            memories_asked: f.get("memories_offer") == Some("asked"),
            graph_tags: f.flag("graph_tags", false),
            graph_orphans: f.flag("graph_orphans", true),
            graph_templates: f.flag("graph_templates", false),
            graph_daily: f.flag("graph_daily", true),
            graph_folder_colors: f.flag("graph_folder_colors", false),
            graph_depth: f.value("graph_depth", 1usize).clamp(1, 2),
            colored_headings: f.flag("colored_headings", false),
            zen_dim: f.flag("zen_dim", false),
            spell_check: f.flag("spell_check", true),
            spell_lang: f.text_or("spell_lang", ""),
            link_apps: f.text_or("link_apps", "").split(',').map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()).collect(),
        }
    }

    /// Writes every key into the file as it is on disk now, keeping the keys it doesn't know.
    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let join = |v: Vec<String>| v.into_iter().map(|x| x.replace(['\n', SEP], " ")).collect::<Vec<_>>().join(&SEP.to_string());
        let mut f = rivet_xdg::settings::Settings::load(PROGRAM);
        self.look.store(&mut f);
        self.ai.store(&mut f);
        self.keys.store(&mut f);
        f.set(rivet_menu::bar::KEY, self.show_menubar);
        f.set("show_statusbar", self.show_statusbar);
        f.set("show_sidebar", self.show_sidebar);
        f.set("panels", self.layout.to_text());
        f.set("split", self.layout.split);
        f.set("show_properties", self.show_properties);
        f.set("builtin_icons", self.builtin_icons);
        f.set("ui_font", &self.ui_font);
        f.set("editor_font", &self.editor_font);
        f.set("mono_font", &self.mono_font);
        f.set("editor_size", self.editor_size);
        f.set("line_spacing", self.line_spacing);
        f.set("note_width", if self.centered { "centered" } else { "full" });
        f.set("show_peek", self.show_peek);
        f.set("edit_mode", if self.live_mode { "live" } else { "source" });
        f.set("show_breadcrumbs", self.show_breadcrumbs);
        f.set("colored_headings", self.colored_headings);
        f.set("zen_dim", self.zen_dim);
        f.set("spell_check", self.spell_check);
        f.set("spell_lang", &self.spell_lang);
        f.set("link_apps", self.link_apps.join(","));
        f.set("daily_notes", self.daily_notes);
        f.set("super_todos", self.super_todos);
        f.set("journal_blocks", self.journal_blocks);
        f.set("todo_view", if self.todo_board { "board" } else { "list" });
        f.set("todo_width", if self.todo_centered { "centered" } else { "full" });
        f.set("todo_tags", self.todo_tags.join(","));
        f.set("daily_folder", &self.daily_folder);
        f.set("daily_template", &self.daily_template);
        f.set("templates_folder", &self.templates_folder);
        f.set("attachments_folder", &self.attachments_folder);
        f.set("note_widths", join(self.note_widths.iter().map(|(p, c)| format!("{}{}", if *c { 'c' } else { 'f' }, p.to_string_lossy())).collect()));
        f.set("vaults", join(self.vaults.iter().map(|p| p.to_string_lossy().into_owned()).collect()));
        f.set("collapsed", join(self.collapsed.clone()));
        f.set("memories_offer", if self.memories_asked { "asked" } else { "" });
        f.set("graph_tags", self.graph_tags);
        f.set("graph_orphans", self.graph_orphans);
        f.set("graph_templates", self.graph_templates);
        f.set("graph_daily", self.graph_daily);
        f.set("graph_folder_colors", self.graph_folder_colors);
        f.set("graph_depth", self.graph_depth);
        if let Err(e) = f.save(PROGRAM) {
            eprintln!("{}", rivet_i18n::t!("cli-settings-failed", program = PROGRAM, error = e.to_string()));
        }
    }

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
        let s = Settings::from_file(&f);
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
