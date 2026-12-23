//! Everything a key can do in Rivet Vice, each declared once: the menus, the Keyboard page,
//! Quick Actions and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.extract_all=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const OPEN: Action = standard::OPEN.titled("Open Archive…"); // check-app: allow (its words are action-ID in locales)
pub const COMPRESS_FILES: Action = Action::new("compress_files", "Compress Files…", "File", "Ctrl+N"); // check-app: allow (its words are action-ID in locales)
pub const COMPRESS_FOLDER: Action = Action::new("compress_folder", "Compress a Folder…", "File", ""); // check-app: allow (its words are action-ID in locales)
pub const ADD_FILES: Action = Action::new("add_files", "Add Files…", "File", ""); // check-app: allow (its words are action-ID in locales)
pub const EXTRACT_ALL: Action = Action::new("extract_all", "Extract All…", "File", "Ctrl+E"); // check-app: allow (its words are action-ID in locales)
pub const EXTRACT_SELECTED: Action = Action::new("extract_selected", "Extract Selected…", "File", ""); // check-app: allow (its words are action-ID in locales)
pub const SHOW_IN_FILES: Action = Action::new("show_in_files", "Show in Files", "File", ""); // check-app: allow (its words are action-ID in locales)
pub const QUIT: Action = standard::QUIT;

pub const SELECT_ALL: Action = standard::SELECT_ALL;
pub const CLEAR_SELECTION: Action = Action::new("clear_selection", "Clear Selection", "Edit", "Esc").browse(); // check-app: allow (its words are action-ID in locales)
pub const FIND: Action = standard::FIND;
pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");

pub const MENU_BAR: Action = standard::MENU_BAR.titled("Show Menu Bar").group("View"); // check-app: allow (its words are action-ID in locales)

pub const UP: Action = standard::UP.titled("Up a Folder").keys("Backspace, Alt+Up").browse(); // check-app: allow (its words are action-ID in locales)

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet Vice", "Help", ""); // check-app: allow (its words are action-ID in locales)

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[OPEN, COMPRESS_FILES, COMPRESS_FOLDER, ADD_FILES, EXTRACT_ALL, EXTRACT_SELECTED, SHOW_IN_FILES, QUIT, SELECT_ALL, CLEAR_SELECTION, FIND, PREFERENCES, MENU_BAR, UP, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: "Edit", label: "Close find", keys: "Esc" }, Fixed { group: "Edit", label: "Add to the selection", keys: "Ctrl+click" }, Fixed { group: "Edit", label: "Select a run", keys: "Shift+click" }, Fixed { group: "Go", label: "Open a folder", keys: "Enter" }];

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::keys::Keymap;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn alt_up_goes_up_a_folder_beside_backspace() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&UP), "Backspace, Alt+Up");
        assert_eq!(map.shown(&UP), "Backspace");
        assert_eq!(map.text(&KEYBOARD_SHORTCUTS), "F1, Ctrl+?");
        assert_eq!(map.text(&QUICK_ACTIONS), "Ctrl+Shift+P");
    }
}
