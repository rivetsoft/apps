//! Everything a key can do in Rivet FTP, each declared once: the menus, the Keyboard page and
//! the keys themselves read these (rivet_look::keys). The ids are written in the settings file
//! (`keys.new_folder=…`), so they never change.

use rivet_look::keys::Action;
use rivet_menu::standard;

pub const NEW_FOLDER: Action = standard::NEW_FOLDER.titled("Create New Folder");
pub const PREVIEW: Action = Action::new("preview", "Preview", "File", "Space").browse();
pub const OPEN_IN_EDITOR: Action = Action::new("open_in_editor", "Open in Editor", "File", "F4").browse();
pub const PROPERTIES: Action = standard::PROPERTIES.keys("Ctrl+I, Alt+Enter").browse();
pub const NEW_WINDOW: Action = standard::NEW_WINDOW.keys("Ctrl+N");
pub const NEW_TAB: Action = standard::NEW_TAB.group("File");
pub const NEW_CONNECTION: Action = Action::new("new_connection", "New Connection…", "File", "Ctrl+Shift+K");
pub const QUICK_CONNECT: Action = Action::new("quick_connect", "Quick Connect", "File", "Ctrl+K");
pub const EDIT_CONNECTION: Action = Action::new("edit_connection", "Edit Connection…", "File", "");
pub const DISCONNECT: Action = Action::new("disconnect", "Disconnect", "File", "Ctrl+Shift+D");
pub const CLOSE_TAB: Action = standard::CLOSE_TAB.group("File");
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+Q");

pub const SELECT_ALL: Action = standard::SELECT_ALL;
pub const COPY_LOCATION: Action = Action::new("copy_location", "Copy Location", "Edit", "");
pub const RENAME: Action = standard::RENAME.titled("Rename…");
pub const DELETE: Action = Action::new("delete", "Delete from Server…", "Edit", "Delete").browse();
pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");

pub const RELOAD: Action = standard::RELOAD;
pub const HIDDEN_FILES: Action = Action::new("hidden_files", "Show Hidden Files", "View", "Ctrl+H");
pub const SIDEBAR: Action = standard::SIDEBAR.titled("Saved Connections");
pub const TRANSFERS: Action = Action::new("transfers", "Transfers", "View", "F8");
pub const MENU_BAR: Action = standard::MENU_BAR.group("View");
pub const SORT_NAME: Action = Action::new("sort_name", "Sort by Name", "View", "");
pub const SORT_SIZE: Action = Action::new("sort_size", "Sort by Size", "View", "");
pub const SORT_MODIFIED: Action = Action::new("sort_modified", "Sort by Date Modified", "View", "");
pub const SORT_REVERSED: Action = Action::new("sort_reversed", "Reversed Order", "View", "");

pub const UP: Action = standard::UP.keys("Backspace, Alt+Up").browse();
pub const HOME: Action = Action::new("home", "Home", "Go", "Alt+Home");
pub const SERVER_HOME: Action = Action::new("server_home", "Server Home", "Go", "");
pub const LOCATION: Action = Action::new("location", "Location…", "Go", "Ctrl+L");
pub const OTHER_PANE: Action = Action::new("other_pane", "Other Pane", "Go", "Tab").browse();
pub const NEXT_TAB: Action = standard::NEXT_TAB.group("Go");
pub const PREVIOUS_TAB: Action = standard::PREVIOUS_TAB.group("Go");

pub const UPLOAD: Action = Action::new("upload", "Upload", "Transfer", "Ctrl+U");
pub const DOWNLOAD: Action = Action::new("download", "Download", "Transfer", "Ctrl+D");
pub const CLEAR_FINISHED: Action = Action::new("clear_finished", "Clear Finished", "Transfer", "");

pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet FTP", "Help", "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    NEW_FOLDER,
    PREVIEW,
    OPEN_IN_EDITOR,
    PROPERTIES,
    NEW_WINDOW,
    NEW_TAB,
    NEW_CONNECTION,
    QUICK_CONNECT,
    EDIT_CONNECTION,
    DISCONNECT,
    CLOSE_TAB,
    CLOSE_WINDOW,
    SELECT_ALL,
    COPY_LOCATION,
    RENAME,
    DELETE,
    PREFERENCES,
    RELOAD,
    HIDDEN_FILES,
    SIDEBAR,
    TRANSFERS,
    MENU_BAR,
    SORT_NAME,
    SORT_SIZE,
    SORT_MODIFIED,
    SORT_REVERSED,
    UP,
    HOME,
    SERVER_HOME,
    LOCATION,
    OTHER_PANE,
    NEXT_TAB,
    PREVIOUS_TAB,
    UPLOAD,
    DOWNLOAD,
    CLEAR_FINISHED,
    KEYBOARD_SHORTCUTS,
    ABOUT,
];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[rivet_look::keys::Fixed] =
    &[rivet_look::keys::Fixed { group: "Go", label: "Move through the list", keys: "Up / Down" }, rivet_look::keys::Fixed { group: "Go", label: "Extend the selection", keys: "Shift+Up / Down" }, rivet_look::keys::Fixed { group: "Go", label: "Open a folder, or send a file across", keys: "Enter" }];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn ctrl_n_opens_a_window_and_ctrl_shift_n_makes_a_folder() {
        let map = rivet_look::keys::Keymap::new(ALL);
        assert_eq!(map.text(&NEW_WINDOW), "Ctrl+N");
        assert_eq!(map.text(&NEW_FOLDER), "Ctrl+Shift+N");
    }
}
