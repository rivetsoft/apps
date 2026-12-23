//! Everything a key can do in Rivet Edit, each declared once: the menus, the command list, the
//! Keyboard page and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.save_all=…`), so they never change. The editor's own commands
//! (`text()`) work while the code has the keyboard; the rest work anywhere in the window.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const FILE: &str = "File";
const FIND: &str = "Find";
const LINES: &str = "Cursors and lines";
const CODE: &str = "Code";
const VIEW: &str = "View";
const GO: &str = "Go";
const TABS: &str = "Tabs";
const GIT: &str = "Git";
const WINDOW: &str = "Window";
const TERM: &str = "Terminal";
const VIM: &str = "Vim keys (when on)";

pub const NEW_FILE: Action = Action::new("new_file", "New File", FILE, "Ctrl+N");
pub const NEW_WINDOW: Action = standard::NEW_WINDOW;
pub const OPEN_FOLDER: Action = standard::OPEN_FOLDER.titled("Open Folder…").keys("Ctrl+O");
pub const OPEN_IN_NEW_WINDOW: Action = Action::new("open_in_new_window", "Open in New Window…", FILE, "");
pub const OPEN_FILE: Action = Action::new("open_file", "Open File…", FILE, "");
pub const SAVE: Action = standard::SAVE;
pub const SAVE_AS: Action = standard::SAVE_AS.titled("Save As…");
pub const SAVE_ALL: Action = standard::SAVE_ALL;
pub const QUIT: Action = standard::QUIT;

pub const UNDO: Action = standard::UNDO.text();
pub const REDO: Action = standard::REDO.text();

pub const FIND_IN_FILE: Action = standard::FIND.group(FIND);
pub const REPLACE: Action = standard::REPLACE.group(FIND);
pub const FIND_NEXT: Action = standard::FIND_NEXT.group(FIND);
pub const FIND_PREVIOUS: Action = standard::FIND_PREVIOUS.group(FIND);
pub const SEARCH_FOLDER: Action = Action::new("search_folder", "Search in Folder", FIND, "Ctrl+Shift+F");

pub const ADD_NEXT_MATCH: Action = Action::new("add_next_match", "Add Next Match", LINES, "Ctrl+D").text();
pub const EVERY_MATCH: Action = Action::new("every_match", "Select Every Match", LINES, "Ctrl+Shift+L").text();
pub const CURSOR_ABOVE: Action = Action::new("cursor_above", "Add Cursor Above", LINES, "Ctrl+Alt+Up").text();
pub const CURSOR_BELOW: Action = Action::new("cursor_below", "Add Cursor Below", LINES, "Ctrl+Alt+Down").text();
pub const MOVE_LINES_UP: Action = Action::new("move_lines_up", "Move Lines Up", LINES, "Alt+Up").text();
pub const MOVE_LINES_DOWN: Action = Action::new("move_lines_down", "Move Lines Down", LINES, "Alt+Down").text();
pub const COPY_LINES_UP: Action = Action::new("copy_lines_up", "Copy Lines Up", LINES, "Alt+Shift+Up").text();
pub const COPY_LINES_DOWN: Action = Action::new("copy_lines_down", "Copy Lines Down", LINES, "Alt+Shift+Down").text();
pub const DELETE_LINES: Action = Action::new("delete_lines", "Delete Lines", LINES, "Ctrl+Shift+K").text();
pub const SELECT_LINE: Action = Action::new("select_line", "Select Line", LINES, "Ctrl+L").text();
pub const EXPAND_SELECTION: Action = Action::new("expand_selection", "Expand Selection", LINES, "Alt+Shift+Right").text();
pub const SHRINK_SELECTION: Action = Action::new("shrink_selection", "Shrink Selection", LINES, "Alt+Shift+Left").text();
pub const COMMENT: Action = Action::new("comment", "Comment Out", LINES, "Ctrl+/").text();
pub const INDENT: Action = Action::new("indent", "Indent", LINES, "Ctrl+]").text();
pub const OUTDENT: Action = Action::new("outdent", "Outdent", LINES, "Ctrl+[").text();
pub const LINE_BELOW: Action = Action::new("line_below", "New Line Below", LINES, "Ctrl+Enter").text();
pub const LINE_ABOVE: Action = Action::new("line_above", "New Line Above", LINES, "Ctrl+Shift+Enter").text();
pub const SUGGESTIONS: Action = Action::new("suggestions", "Suggestions", LINES, "Ctrl+Space").text();

pub const GO_TO_DEFINITION: Action = Action::new("go_to_definition", "Go to Definition", CODE, "F12");
pub const FIND_REFERENCES: Action = Action::new("find_references", "Find References", CODE, "Shift+F12");
pub const RENAME_SYMBOL: Action = Action::new("rename_symbol", "Rename Symbol…", CODE, "F2");
pub const FORMAT_DOCUMENT: Action = Action::new("format_document", "Format Document", CODE, "Alt+Shift+F");
pub const QUICK_FIX: Action = Action::new("quick_fix", "Quick Fix…", CODE, "Ctrl+.");
pub const BACK: Action = standard::BACK.group(CODE);
pub const FORWARD: Action = standard::FORWARD.group(CODE);

pub const SIDEBAR: Action = standard::SIDEBAR;
pub const WORD_WRAP: Action = Action::new("word_wrap", "Word Wrap", VIEW, "Alt+Z");
pub const LINE_NUMBERS: Action = Action::new("line_numbers", "Line Numbers", VIEW, "");
pub const STATUS_BAR: Action = Action::new("status_bar", "Status Bar", VIEW, "");
pub const MENU_BAR: Action = standard::MENU_BAR.group(VIEW);
pub const BIGGER_CODE: Action = standard::ZOOM_IN.titled("Bigger Code");
pub const SMALLER_CODE: Action = standard::ZOOM_OUT.titled("Smaller Code");
pub const USUAL_CODE_SIZE: Action = standard::ZOOM_RESET.titled("Usual Code Size");
pub const FOLD: Action = Action::new("fold", "Fold", VIEW, "Ctrl+Shift+[").text();
pub const UNFOLD: Action = Action::new("unfold", "Unfold", VIEW, "Ctrl+Shift+]").text();
pub const FOLD_ALL: Action = Action::new("fold_all", "Fold All", VIEW, "").text();
pub const UNFOLD_ALL: Action = Action::new("unfold_all", "Unfold All", VIEW, "").text();

pub const TERMINAL: Action = Action::new("toggle_terminal", "Terminal", TERM, "Ctrl+`");
pub const NEW_TERMINAL: Action = Action::new("new_terminal", "New Terminal", TERM, "Ctrl+Shift+`");
pub const CLOSE_TERMINAL: Action = Action::new("close_terminal", "Close Terminal", TERM, "");
/// Copy and paste while a terminal has the keyboard: Ctrl+C and Ctrl+V are the program's there.
pub const TERMINAL_COPY: Action = Action::new("terminal_copy", "Copy", TERM, "Ctrl+Shift+C");
pub const TERMINAL_PASTE: Action = Action::new("terminal_paste", "Paste", TERM, "Ctrl+Shift+V, Shift+Insert");

pub const GO_TO_FILE: Action = standard::QUICK_OPEN.titled("Go to File…");
pub const GO_TO_LINE: Action = Action::new("go_to_line", "Go to Line…", GO, "Ctrl+G");

pub const NEXT_TAB: Action = standard::NEXT_TAB;
pub const PREVIOUS_TAB: Action = standard::PREVIOUS_TAB;
pub const CLOSE_TAB: Action = standard::CLOSE_TAB;
pub const REOPEN_TAB: Action = standard::REOPEN_TAB;
pub const TAB_1: Action = Action::new("tab_1", "Go to Tab 1", TABS, "Alt+1");
pub const TAB_2: Action = Action::new("tab_2", "Go to Tab 2", TABS, "Alt+2");
pub const TAB_3: Action = Action::new("tab_3", "Go to Tab 3", TABS, "Alt+3");
pub const TAB_4: Action = Action::new("tab_4", "Go to Tab 4", TABS, "Alt+4");
pub const TAB_5: Action = Action::new("tab_5", "Go to Tab 5", TABS, "Alt+5");
pub const TAB_6: Action = Action::new("tab_6", "Go to Tab 6", TABS, "Alt+6");
pub const TAB_7: Action = Action::new("tab_7", "Go to Tab 7", TABS, "Alt+7");
pub const TAB_8: Action = Action::new("tab_8", "Go to Tab 8", TABS, "Alt+8");
pub const TAB_9: Action = Action::new("tab_9", "Go to Tab 9", TABS, "Alt+9");
/// Go to Tab 1 to 9, in order.
pub const TABS_BY_NUMBER: [Action; 9] = [TAB_1, TAB_2, TAB_3, TAB_4, TAB_5, TAB_6, TAB_7, TAB_8, TAB_9];

pub const SHOW_GIT: Action = Action::new("show_git", "Show Git", GIT, "Ctrl+Shift+G");
pub const COMMIT: Action = Action::new("commit", "Commit", GIT, "");
pub const STAGE_FILE: Action = Action::new("stage_file", "Stage This File", GIT, "");
pub const UNSTAGE_FILE: Action = Action::new("unstage_file", "Unstage This File", GIT, "");
pub const NEXT_CHANGE: Action = Action::new("next_change", "Next Change", GIT, "Alt+F5");
pub const PREVIOUS_CHANGE: Action = Action::new("previous_change", "Previous Change", GIT, "Alt+Shift+F5");
pub const SHOW_CHANGE: Action = Action::new("show_change", "Show Change", GIT, "");
pub const SWITCH_BRANCH: Action = Action::new("switch_branch", "Switch Branch…", GIT, "");
pub const FETCH: Action = Action::new("fetch", "Fetch", GIT, "");
pub const PULL: Action = Action::new("pull", "Pull", GIT, "");
pub const PUSH: Action = Action::new("push", "Push", GIT, "");
/// Push, in the menu, for a branch the server doesn't have yet. It runs Push.
pub const PUBLISH_BRANCH: Action = Action::new("publish_branch", "Publish Branch", GIT, "");

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const PREFERENCES: Action = standard::PREFERENCES;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;
pub const ABOUT: Action = Action::new("about", "About Rivet Edit", WINDOW, "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    NEW_FILE,
    NEW_WINDOW,
    OPEN_FOLDER,
    OPEN_IN_NEW_WINDOW,
    OPEN_FILE,
    SAVE,
    SAVE_AS,
    SAVE_ALL,
    QUIT,
    UNDO,
    REDO,
    FIND_IN_FILE,
    REPLACE,
    FIND_NEXT,
    FIND_PREVIOUS,
    SEARCH_FOLDER,
    ADD_NEXT_MATCH,
    EVERY_MATCH,
    CURSOR_ABOVE,
    CURSOR_BELOW,
    MOVE_LINES_UP,
    MOVE_LINES_DOWN,
    COPY_LINES_UP,
    COPY_LINES_DOWN,
    DELETE_LINES,
    SELECT_LINE,
    EXPAND_SELECTION,
    SHRINK_SELECTION,
    COMMENT,
    INDENT,
    OUTDENT,
    LINE_BELOW,
    LINE_ABOVE,
    SUGGESTIONS,
    GO_TO_DEFINITION,
    FIND_REFERENCES,
    RENAME_SYMBOL,
    FORMAT_DOCUMENT,
    QUICK_FIX,
    BACK,
    FORWARD,
    SIDEBAR,
    WORD_WRAP,
    LINE_NUMBERS,
    STATUS_BAR,
    MENU_BAR,
    BIGGER_CODE,
    SMALLER_CODE,
    USUAL_CODE_SIZE,
    FOLD,
    UNFOLD,
    FOLD_ALL,
    UNFOLD_ALL,
    TERMINAL,
    NEW_TERMINAL,
    CLOSE_TERMINAL,
    TERMINAL_COPY,
    TERMINAL_PASTE,
    GO_TO_FILE,
    GO_TO_LINE,
    NEXT_TAB,
    PREVIOUS_TAB,
    CLOSE_TAB,
    REOPEN_TAB,
    TAB_1,
    TAB_2,
    TAB_3,
    TAB_4,
    TAB_5,
    TAB_6,
    TAB_7,
    TAB_8,
    TAB_9,
    SHOW_GIT,
    COMMIT,
    STAGE_FILE,
    UNSTAGE_FILE,
    NEXT_CHANGE,
    PREVIOUS_CHANGE,
    SHOW_CHANGE,
    SWITCH_BRANCH,
    FETCH,
    PULL,
    PUSH,
    QUICK_ACTIONS,
    PREFERENCES,
    KEYBOARD_SHORTCUTS,
    ABOUT,
];

/// Keys the Keyboard page shows that can't change: the mouse, the editor's own text keys, and
/// Vim's.
pub const FIXED: &[Fixed] = &[
    Fixed { group: LINES, label: "Another cursor", keys: "Alt+click" },
    Fixed { group: LINES, label: "Back to one cursor", keys: "Esc" },
    Fixed { group: LINES, label: "Delete to the line's start / end", keys: "Ctrl+U / Ctrl+K" },
    Fixed { group: CODE, label: "Go to the definition of the word you click", keys: "Ctrl+click" },
    Fixed { group: GIT, label: "Commit, in the message", keys: "Ctrl+Enter" },
    Fixed { group: VIM, label: "Insert / append / new line", keys: "i a I A o O" },
    Fixed { group: VIM, label: "Back to Normal", keys: "Esc  or  Ctrl+[" },
    Fixed { group: VIM, label: "Move", keys: "h j k l  w b e  0 ^ $  gg G  { }  %" },
    Fixed { group: VIM, label: "To a character", keys: "f t F T  ; ," },
    Fixed { group: VIM, label: "Delete / change / copy", keys: "d c y + a motion, or dd cc yy" },
    Fixed { group: VIM, label: "Inside / around", keys: "iw aw  i\" a\"  i( a(  i{ a{" },
    Fixed { group: VIM, label: "Put / undo / redo", keys: "p P  u  Ctrl+R" },
    Fixed { group: VIM, label: "Half a page down / up", keys: "Ctrl+D / Ctrl+U" },
    Fixed { group: VIM, label: "Repeat the last change", keys: "." },
    Fixed { group: VIM, label: "Select", keys: "v  V" },
    Fixed { group: VIM, label: "Fold, unfold, toggle", keys: "zc  zo  za" },
    Fixed { group: VIM, label: "Fold all, unfold all", keys: "zM  zR" },
    Fixed { group: VIM, label: "Search", keys: "/ ?  n N  * #" },
    Fixed { group: VIM, label: "Definition, references, what it is", keys: "gd  gr  K" },
    Fixed { group: VIM, label: "Save, close, a line", keys: ":w  :q  :wq  :42" },
    Fixed { group: VIM, label: "Replace", keys: ":s/old/new/g  :%s/old/new/g" },
];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers};
    use rivet_look::keys::{Keymap, Scope};

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    fn press(map: &Keymap, key: Key, modifiers: Modifiers, scope: Scope) -> Vec<&'static str> {
        let mut events = vec![Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers }];
        map.take_from(&mut events, modifiers, |s| s == scope)
    }

    #[test]
    fn ctrl_shift_s_is_save_as_and_ctrl_alt_s_saves_all() {
        let map = Keymap::new(ALL);
        assert_eq!(press(&map, Key::S, Modifiers::COMMAND | Modifiers::SHIFT, Scope::Window), vec!["save_as"]);
        assert_eq!(press(&map, Key::S, Modifiers::COMMAND | Modifiers::ALT, Scope::Window), vec!["save_all"]);
        assert_eq!(press(&map, Key::S, Modifiers::COMMAND, Scope::Window), vec!["save"]);
    }

    #[test]
    fn tabs_go_both_ways_and_by_number() {
        let map = Keymap::new(ALL);
        assert_eq!(press(&map, Key::Tab, Modifiers::COMMAND | Modifiers::SHIFT, Scope::Window), vec!["previous_tab"]);
        assert_eq!(press(&map, Key::PageUp, Modifiers::COMMAND, Scope::Window), vec!["previous_tab"]);
        assert_eq!(press(&map, Key::Num3, Modifiers::ALT, Scope::Window), vec!["tab_3"]);
        assert_eq!(press(&map, Key::Num0, Modifiers::COMMAND, Scope::Window), vec!["zoom_reset"]);
    }

    #[test]
    fn fold_is_not_outdent() {
        let map = Keymap::new(ALL);
        let mut events = vec![Event::Key { key: Key::OpenCurlyBracket, physical_key: Some(Key::OpenBracket), pressed: true, repeat: false, modifiers: Modifiers::COMMAND | Modifiers::SHIFT }];
        assert_eq!(map.take_from(&mut events, Modifiers::COMMAND | Modifiers::SHIFT, |s| s == Scope::Text), vec!["fold"]);
        assert_eq!(press(&map, Key::OpenBracket, Modifiers::COMMAND, Scope::Text), vec!["outdent"]);
    }
}
