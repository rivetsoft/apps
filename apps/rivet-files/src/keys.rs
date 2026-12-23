//! Everything a key can do in Rivet Files, each declared once: the menus, Quick Actions, the
//! toolbar's tips, the Keyboard page and the keys themselves read these (rivet_look::keys). The
//! ids are written in the settings file (`keys.new_folder=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const FILE: &str = "File";
const EDIT: &str = "Edit";
const VIEW: &str = "View";
const GO: &str = "Go";
const TABS: &str = "Tabs";
const WINDOW: &str = "Window";
const VIM: &str = "Vim keys";

pub const NEW_FOLDER: Action = standard::NEW_FOLDER.titled("Create New Folder").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const NEW_DOCUMENT: Action = Action::new("new_document", "Create New Document", FILE, "").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const NEW_WINDOW: Action = standard::NEW_WINDOW.keys("Ctrl+N");
pub const PREVIEW: Action = Action::new("preview", "Preview", FILE, "Space").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const OPEN_IN_TERMINAL: Action = Action::new("open_in_terminal", "Open in Terminal", FILE, ""); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const PROPERTIES: Action = standard::PROPERTIES.keys("Ctrl+I, Alt+Enter").browse();
pub const ADD_BOOKMARK: Action = Action::new("add_bookmark", "Add to Bookmarks", FILE, "Ctrl+D").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+Q");

pub const UNDO: Action = standard::UNDO.browse();
pub const REDO: Action = standard::REDO.browse();
pub const SELECT_ALL: Action = standard::SELECT_ALL;
pub const COPY_LOCATION: Action = Action::new("copy_location", "Copy Location", EDIT, ""); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const RENAME: Action = standard::RENAME.titled("Rename…"); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const TRASH: Action = standard::TRASH;
pub const DELETE: Action = standard::DELETE;

pub const RELOAD: Action = standard::RELOAD.keys("F5, Ctrl+R").browse();
pub const ICONS: Action = Action::new("view_icons", "Icons", VIEW, "Ctrl+1").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const LIST: Action = Action::new("view_list", "List", VIEW, "Ctrl+2").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const COMPACT: Action = Action::new("view_compact", "Compact", VIEW, "Ctrl+3").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const COLUMNS: Action = Action::new("view_columns", "Columns", VIEW, "Ctrl+4").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const HIDDEN_FILES: Action = Action::new("hidden_files", "Show Hidden Files", VIEW, "Ctrl+H").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const SIDEBAR: Action = standard::SIDEBAR;
pub const PEEK: Action = Action::new("peek", "Peek", VIEW, "F11"); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const STATUS_BAR: Action = Action::new("status_bar", "Status Bar", VIEW, "F8"); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const MENU_BAR: Action = standard::MENU_BAR.group(VIEW);
pub const SPLIT_VIEW: Action = Action::new("split_view", "Split View", VIEW, "F3"); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const OTHER_PANE: Action = standard::NEXT_PANE.titled("Other Pane").group(VIEW); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const ZEN: Action = standard::ZEN;
pub const TERMINAL_MODE: Action = Action::new("terminal_mode", "Terminal Mode", VIEW, "F7"); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const FILTERS: Action = Action::new("filters", "Filters", VIEW, "Ctrl+Shift+F"); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const ZOOM_IN: Action = standard::ZOOM_IN.keys("Ctrl++, Ctrl+=").browse();
pub const ZOOM_OUT: Action = standard::ZOOM_OUT.browse();
pub const ZOOM_RESET: Action = standard::ZOOM_RESET.browse();

pub const BACK: Action = standard::BACK.keys("Alt+Left, Backspace").browse();
pub const FORWARD: Action = standard::FORWARD.browse();
pub const UP: Action = standard::UP.browse();
pub const HOME: Action = Action::new("home", "Home", GO, "Alt+Home").browse(); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const LOCATION: Action = Action::new("location", "Location…", GO, "Ctrl+L"); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const SEARCH: Action = standard::FIND.titled("Search for Files…").group(GO); // check-app: allow (its English label; the words people read are action-ID in locales)
pub const QUICK_OPEN: Action = standard::QUICK_OPEN;

pub const NEW_TAB: Action = standard::NEW_TAB;
pub const CLOSE_TAB: Action = standard::CLOSE_TAB;
pub const NEXT_TAB: Action = standard::NEXT_TAB;
pub const PREVIOUS_TAB: Action = standard::PREVIOUS_TAB;
pub const MOVE_TAB_RIGHT: Action = standard::MOVE_TAB_RIGHT;
pub const MOVE_TAB_LEFT: Action = standard::MOVE_TAB_LEFT;

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const PREFERENCES: Action = standard::PREFERENCES;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    NEW_FOLDER,
    NEW_DOCUMENT,
    NEW_WINDOW,
    PREVIEW,
    OPEN_IN_TERMINAL,
    PROPERTIES,
    ADD_BOOKMARK,
    CLOSE_WINDOW,
    UNDO,
    REDO,
    SELECT_ALL,
    COPY_LOCATION,
    RENAME,
    TRASH,
    DELETE,
    RELOAD,
    ICONS,
    LIST,
    COMPACT,
    COLUMNS,
    HIDDEN_FILES,
    SIDEBAR,
    PEEK,
    STATUS_BAR,
    MENU_BAR,
    SPLIT_VIEW,
    OTHER_PANE,
    ZEN,
    TERMINAL_MODE,
    FILTERS,
    ZOOM_IN,
    ZOOM_OUT,
    ZOOM_RESET,
    BACK,
    FORWARD,
    UP,
    HOME,
    LOCATION,
    SEARCH,
    QUICK_OPEN,
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    MOVE_TAB_RIGHT,
    MOVE_TAB_LEFT,
    QUICK_ACTIONS,
    PREFERENCES,
    KEYBOARD_SHORTCUTS,
];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: FILE, label: "Step through the preview", keys: "Left / Right" },
    Fixed { group: EDIT, label: "Copy / cut / paste", keys: "Ctrl+C / Ctrl+X / Ctrl+V" },
    Fixed { group: EDIT, label: "Clear the selection", keys: "Esc" },
    Fixed { group: GO, label: "Move between items", keys: "Arrows" },
    Fixed { group: GO, label: "Extend the selection", keys: "Shift+Up / Shift+Down" },
    Fixed { group: GO, label: "First / last item", keys: "Home / End" },
    Fixed { group: GO, label: "Open", keys: "Enter" },
    Fixed { group: GO, label: "Complete the suggested folder", keys: "Tab" },
    Fixed { group: GO, label: "Search subfolders too, from the search box", keys: "Enter" },
    Fixed { group: TABS, label: "Go to a tab", keys: "Alt+1 to Alt+9" },
    Fixed { group: WINDOW, label: "Open the menus on the panel", keys: "F10" },
];

/// The Vim keys, shown on the Keyboard page while they're on.
pub const VIM_KEYS: &[Fixed] = &[
    Fixed { group: VIM, label: "Move down / up", keys: "j / k" },
    Fixed { group: VIM, label: "Left / right (in the list: parent / open)", keys: "h / l" },
    Fixed { group: VIM, label: "Parent folder / open", keys: "- / o" },
    Fixed { group: VIM, label: "First / last item", keys: "g g / G" },
    Fixed { group: VIM, label: "Counts: move 5, go to item 10", keys: "5 j / 1 0 G" },
    Fixed { group: VIM, label: "Visual: select as you move (Esc ends)", keys: "V" },
    Fixed { group: VIM, label: "Copy", keys: "y y" },
    Fixed { group: VIM, label: "Cut", keys: "d d or x" },
    Fixed { group: VIM, label: "Paste", keys: "p" },
    Fixed { group: VIM, label: "Rename", keys: "c w" },
    Fixed { group: VIM, label: "Move to Trash", keys: "D" },
    Fixed { group: VIM, label: "Hidden files", keys: ". or z h" },
    Fixed { group: VIM, label: "Back / forward", keys: "H / L" },
    Fixed { group: VIM, label: "Search this folder", keys: "/" },
    Fixed { group: VIM, label: "Quick Actions", keys: ":" },
    Fixed { group: VIM, label: "Home", keys: "~" },
];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers};
    use rivet_look::keys::Keymap;

    fn press(key: Key, modifiers: Modifiers) -> Vec<&'static str> {
        let mut events = vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }];
        Keymap::new(ALL).take_from(&mut events, modifiers, |_| true)
    }

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn ctrl_n_opens_a_window_and_ctrl_shift_n_makes_a_folder() {
        assert_eq!(press(Key::N, Modifiers::COMMAND), vec![NEW_WINDOW.id]);
        assert_eq!(press(Key::N, Modifiers::COMMAND | Modifiers::SHIFT), vec![NEW_FOLDER.id]);
    }

    #[test]
    fn backspace_and_alt_left_go_back_and_alt_up_goes_up() {
        assert_eq!(press(Key::Backspace, Modifiers::NONE), vec![BACK.id]);
        assert_eq!(press(Key::ArrowLeft, Modifiers::ALT), vec![BACK.id]);
        assert_eq!(press(Key::ArrowUp, Modifiers::ALT), vec![UP.id]);
    }

    #[test]
    fn ctrl_q_closes_the_window_and_the_menus_show_it() {
        assert_eq!(press(Key::Q, Modifiers::COMMAND), vec![CLOSE_WINDOW.id]);
        assert_eq!(Keymap::new(ALL).shown(&CLOSE_WINDOW), "Ctrl+Q");
        assert_eq!(Keymap::new(ALL).shown(&ZOOM_IN), "Ctrl++");
    }
}
