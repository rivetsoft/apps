//! Everything a key can do in Rivet Notes, each declared once: the menus, Quick Actions, the
//! Keyboard page and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.new_note=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_md::format::Fmt;
use rivet_menu::standard;

const NOTE: &str = "Note";
const EDIT: &str = "Edit";
const VIEW: &str = "View";
const GO: &str = "Go";
const FORMAT: &str = "Format";
const JOURNAL: &str = "Journal blocks";
const READING: &str = "Reading view";

pub const NEW_NOTE: Action = Action::new("new_note", "New Note…", NOTE, "Ctrl+N");
pub const FROM_TEMPLATE: Action = Action::new("new_from_template", "New Note from Template…", NOTE, "Ctrl+Alt+N");
pub const DAILY_NOTE: Action = Action::new("daily_note", "Daily Note", NOTE, "Ctrl+D");
pub const NEW_FOLDER: Action = standard::NEW_FOLDER.titled("Create New Folder…").group(NOTE);
pub const SAVE: Action = standard::SAVE.group(NOTE);
pub const RENAME: Action = Action::new("rename", "Rename Note…", NOTE, "F2");
pub const TRASH: Action = standard::TRASH.titled("Move Note to Trash…").group(NOTE);
pub const SUPER_TODO: Action = Action::new("super_todo", "Make Super Todo", NOTE, "Ctrl+Shift+T");
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+Q").group(NOTE);

pub const INSERT_TEMPLATE: Action = Action::new("insert_template", "Insert Template…", EDIT, "Ctrl+Shift+I");
pub const COPY_BLOCK_LINK: Action = Action::new("copy_block_link", "Copy Block Link", EDIT, "Ctrl+Shift+L").text();
pub const FIND: Action = standard::FIND;
pub const PREFERENCES: Action = standard::PREFERENCES.group(EDIT);

pub const BOLD: Action = Action::new("bold", "Bold", FORMAT, "Ctrl+B").text();
pub const ITALIC: Action = Action::new("italic", "Italic", FORMAT, "Ctrl+I").text();
pub const STRIKETHROUGH: Action = Action::new("strikethrough", "Strikethrough", FORMAT, "Ctrl+Shift+X").text();
pub const INLINE_CODE: Action = Action::new("inline_code", "Inline Code", FORMAT, "Ctrl+E").text();
pub const LINK: Action = Action::new("link", "Link", FORMAT, "Ctrl+K").text();
pub const HEADING_1: Action = Action::new("heading_1", "Heading 1", FORMAT, "Ctrl+1").text();
pub const HEADING_2: Action = Action::new("heading_2", "Heading 2", FORMAT, "Ctrl+2").text();
pub const HEADING_3: Action = Action::new("heading_3", "Heading 3", FORMAT, "Ctrl+3").text();
pub const PLAIN_TEXT: Action = Action::new("plain_text", "Plain Text", FORMAT, "Ctrl+0").text();
pub const BULLETED_LIST: Action = Action::new("bulleted_list", "Bulleted List", FORMAT, "Ctrl+Shift+8").text();
pub const NUMBERED_LIST: Action = Action::new("numbered_list", "Numbered List", FORMAT, "Ctrl+Shift+7").text();
pub const TODO_LIST: Action = Action::new("todo_list", "Todo List", FORMAT, "Ctrl+Shift+9").text();
pub const TICK_TODO: Action = Action::new("tick_todo", "Tick Todo", FORMAT, "Ctrl+Enter").text();
pub const QUOTE: Action = Action::new("quote", "Quote", FORMAT, "Ctrl+Shift+Q").text();
pub const CODE_BLOCK: Action = Action::new("code_block", "Code Block", FORMAT, "Ctrl+Shift+E").text();
pub const JOURNAL_BLOCK: Action = Action::new("journal_block", "Journal Block", FORMAT, "Ctrl+Shift+J").text();

pub const READING_VIEW: Action = Action::new("reading_view", "Reading View", VIEW, "Ctrl+Space");
pub const GRAPH: Action = Action::new("graph", "Graph", VIEW, "Ctrl+G");
pub const SWITCH_PANELS: Action = Action::new("switch_panels", "Switch Folders and Tags", VIEW, "Shift+F9");
pub const SIDEBAR: Action = standard::SIDEBAR;
pub const PEEK: Action = Action::new("peek", "Peek", VIEW, "F11");
pub const MENU_BAR: Action = standard::MENU_BAR.group(VIEW);
pub const ZEN: Action = standard::ZEN;
pub const RELOAD: Action = standard::RELOAD.titled("Reload Vault");

pub const BACK: Action = standard::BACK.keys("Ctrl+[");
pub const FORWARD: Action = standard::FORWARD.keys("Ctrl+]");
pub const QUICK_OPEN: Action = standard::QUICK_OPEN;

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;

/// The Format menu's actions and what each does, in its order.
pub const FORMATS: [(Action, Fmt); 15] = [
    (BOLD, Fmt::Bold),
    (ITALIC, Fmt::Italic),
    (STRIKETHROUGH, Fmt::Strike),
    (INLINE_CODE, Fmt::Code),
    (LINK, Fmt::Link),
    (HEADING_1, Fmt::Heading(1)),
    (HEADING_2, Fmt::Heading(2)),
    (HEADING_3, Fmt::Heading(3)),
    (PLAIN_TEXT, Fmt::Heading(0)),
    (BULLETED_LIST, Fmt::Bullet),
    (NUMBERED_LIST, Fmt::Numbered),
    (TODO_LIST, Fmt::Task),
    (TICK_TODO, Fmt::ToggleDone),
    (QUOTE, Fmt::Quote),
    (CODE_BLOCK, Fmt::CodeBlock),
];

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    NEW_NOTE,
    FROM_TEMPLATE,
    DAILY_NOTE,
    NEW_FOLDER,
    SAVE,
    RENAME,
    TRASH,
    SUPER_TODO,
    CLOSE_WINDOW,
    INSERT_TEMPLATE,
    COPY_BLOCK_LINK,
    FIND,
    PREFERENCES,
    BOLD,
    ITALIC,
    STRIKETHROUGH,
    INLINE_CODE,
    LINK,
    HEADING_1,
    HEADING_2,
    HEADING_3,
    PLAIN_TEXT,
    BULLETED_LIST,
    NUMBERED_LIST,
    TODO_LIST,
    TICK_TODO,
    QUOTE,
    CODE_BLOCK,
    JOURNAL_BLOCK,
    READING_VIEW,
    GRAPH,
    SWITCH_PANELS,
    SIDEBAR,
    PEEK,
    MENU_BAR,
    ZEN,
    RELOAD,
    BACK,
    FORWARD,
    QUICK_OPEN,
    QUICK_ACTIONS,
    KEYBOARD_SHORTCUTS,
];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: GO, label: "Back / forward", keys: "Mouse side buttons" },
    Fixed { group: READING, label: "Close the reading view", keys: "Esc" },
    Fixed { group: READING, label: "Back", keys: "Backspace / Alt+Left" },
    Fixed { group: READING, label: "Scroll", keys: "Up / Down" },
    Fixed { group: READING, label: "Scroll a page", keys: "PgUp / PgDn, Space" },
    Fixed { group: READING, label: "Top / bottom", keys: "Home / End" },
];

/// The journal blocks' keys, shown on the Keyboard page while the module is on.
pub const JOURNAL_KEYS: &[Fixed] = &[
    Fixed { group: JOURNAL, label: "Indent / outdent a bullet", keys: "Tab / Shift+Tab" },
    Fixed { group: JOURNAL, label: "Move a bullet up / down", keys: "Ctrl+Shift+Up / Down" },
    Fixed { group: JOURNAL, label: "Fold / unfold a bullet", keys: "Ctrl+Up / Down" },
    Fixed { group: JOURNAL, label: "Select a bullet", keys: "Click its dot" },
    Fixed { group: JOURNAL, label: "Select the bullet above / below", keys: "Up / Down" },
    Fixed { group: JOURNAL, label: "Open the selected bullet's menu", keys: "Shift+F10 or Menu" },
    Fixed { group: JOURNAL, label: "Let go of the selected bullet", keys: "Esc" },
    Fixed { group: JOURNAL, label: "Zoom into a bullet", keys: "Ctrl+click its dot" },
    Fixed { group: JOURNAL, label: "Zoom into / out of a bullet", keys: "Alt+Right / Left" },
    Fixed { group: JOURNAL, label: "Zoom out one level", keys: "Esc" },
    Fixed { group: JOURNAL, label: "Zoom all the way out", keys: "Ctrl+Esc (or Shift+Esc)" },
];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers};
    use rivet_look::keys::{Keymap, Scope};

    fn press(key: Key, modifiers: Modifiers, typing: bool) -> Vec<&'static str> {
        let mut events = vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }];
        Keymap::new(ALL).take_from(&mut events, modifiers, |s| s == Scope::Window || (s == Scope::Text) == typing)
    }

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn shift_f9_switches_folders_and_tags_and_ctrl_t_is_free() {
        assert_eq!(press(Key::F9, Modifiers::SHIFT, false), vec![SWITCH_PANELS.id]);
        assert_eq!(press(Key::F9, Modifiers::NONE, false), vec![SIDEBAR.id]);
        assert_eq!(press(Key::T, Modifiers::COMMAND, true), Vec::<&str>::new());
    }

    #[test]
    fn ctrl_q_closes_the_window() {
        assert_eq!(press(Key::Q, Modifiers::COMMAND, false), vec![CLOSE_WINDOW.id]);
    }

    #[test]
    fn formatting_works_only_in_the_note() {
        assert_eq!(press(Key::B, Modifiers::COMMAND, true), vec![BOLD.id]);
        assert_eq!(press(Key::B, Modifiers::COMMAND, false), Vec::<&str>::new());
        assert_eq!(press(Key::Num8, Modifiers::COMMAND | Modifiers::SHIFT, true), vec![BULLETED_LIST.id]);
    }

    #[test]
    fn the_format_menu_follows_the_markdown_order() {
        let ours: Vec<&str> = FORMATS.iter().map(|(a, _)| a.label).collect();
        let md: Vec<&str> = Fmt::ALL.iter().map(|(_, l, _)| *l).collect();
        assert_eq!(ours, md);
        assert!(FORMATS.iter().zip(Fmt::ALL).all(|((_, f), (g, _, _))| *f == g));
    }
}
