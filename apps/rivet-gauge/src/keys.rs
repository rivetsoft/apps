//! Everything a key can do in Rivet Gauge, each declared once: the menus, the Keyboard page, Quick
//! Actions and the keys themselves read these (rivet_look::keys, docs/keyboard.md). The ids are
//! written in the settings file (keys.end_process=…), so they never change. Their words are
//! action-ID in the locales.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const QUIT: Action = standard::QUIT;

pub const FIND: Action = Action::new("find", "Find a Process", "Edit", "Ctrl+F"); // check-app: allow (its words are action-ID in locales)
pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");

pub const PROCESSES: Action = Action::new("processes", "Processes", "View", "Ctrl+1"); // check-app: allow (its words are action-ID in locales)
pub const RESOURCES: Action = Action::new("resources", "Resources", "View", "Ctrl+2"); // check-app: allow (its words are action-ID in locales)
pub const FILE_SYSTEMS: Action = Action::new("file_systems", "File Systems", "View", "Ctrl+3"); // check-app: allow (its words are action-ID in locales)
pub const STARTUP: Action = Action::new("startup", "Startup Apps", "View", "Ctrl+4"); // check-app: allow (its words are action-ID in locales)
pub const TREE: Action = Action::new("tree", "Show as a Tree", "View", "Ctrl+T"); // check-app: allow (its words are action-ID in locales)
pub const EVERYONE: Action = Action::new("everyone", "Every User's Processes", "View", ""); // check-app: allow (its words are action-ID in locales)
pub const REFRESH: Action = Action::new("refresh", "Refresh", "View", "F5"); // check-app: allow (its words are action-ID in locales)
pub const SIDEBAR: Action = standard::SIDEBAR.titled("Show Sidebar"); // check-app: allow (its words are action-ID in locales)

pub const END: Action = Action::new("end_process", "End Process", "Process", "Delete").browse(); // check-app: allow (its words are action-ID in locales)
pub const FORCE_QUIT: Action = Action::new("force_quit", "Force Quit", "Process", "Shift+Delete").browse(); // check-app: allow (its words are action-ID in locales)
pub const END_TREE: Action = Action::new("end_tree", "End Process Tree", "Process", "").browse(); // check-app: allow (its words are action-ID in locales)
pub const PAUSE: Action = Action::new("pause", "Pause", "Process", "").browse(); // check-app: allow (its words are action-ID in locales)
pub const CONTINUE: Action = Action::new("continue", "Continue", "Process", "").browse(); // check-app: allow (its words are action-ID in locales)
pub const PROPERTIES: Action = Action::new("properties", "Properties", "Process", "Alt+Return").browse(); // check-app: allow (its words are action-ID in locales)

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet Gauge", "Help", ""); // check-app: allow (its words are action-ID in locales)

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[QUIT, FIND, PREFERENCES, PROCESSES, RESOURCES, FILE_SYSTEMS, STARTUP, TREE, EVERYONE, REFRESH, SIDEBAR, END, FORCE_QUIT, END_TREE, PAUSE, CONTINUE, PROPERTIES, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: "Window", label: "Close Preferences or a dialog", keys: "Esc" }, Fixed { group: "Process", label: "Choose the process above or below", keys: "Up, Down" }];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }
}
