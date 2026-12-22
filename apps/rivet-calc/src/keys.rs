//! Everything a key can do in Rivet Calc, each declared once: the menus, the Keyboard page, Quick
//! Actions and the keys themselves read these (rivet_look::keys, docs/keyboard.md). The ids are
//! written in the settings file (`keys.standard_mode=…`), so they never change. A standard action
//! (rivet_menu::standard) keeps its standard key unless its id is in keys-exceptions.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const QUIT: Action = standard::QUIT;

pub const COPY_RESULT: Action = Action::new("copy_result", "Copy Answer", "Edit", "Ctrl+Shift+C");
pub const CLEAR: Action = Action::new("clear", "Clear", "Edit", "");
pub const CLEAR_MEMORY: Action = Action::new("clear_memory", "Clear Memory", "Edit", "");
pub const CLEAR_HISTORY: Action = Action::new("clear_history", "Clear History", "Edit", "");
pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");

pub const STANDARD_MODE: Action = Action::new("standard_mode", "Standard Mode", "View", "Ctrl+1");
pub const SCIENTIFIC_MODE: Action = Action::new("scientific_mode", "Scientific Mode", "View", "Ctrl+2");
pub const PROGRAMMER_MODE: Action = Action::new("programmer_mode", "Programmer Mode", "View", "Ctrl+3");
pub const RADIANS: Action = Action::new("radians", "Use Radians", "View", "");
pub const SIDEBAR: Action = standard::SIDEBAR.titled("Show Sidebar");

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet Calc", "Help", "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[QUIT, COPY_RESULT, CLEAR, CLEAR_MEMORY, CLEAR_HISTORY, PREFERENCES, STANDARD_MODE, SCIENTIFIC_MODE, PROGRAMMER_MODE, RADIANS, SIDEBAR, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: "Calculation", label: "Get the answer", keys: "Enter" },
    Fixed { group: "Calculation", label: "Clear the line", keys: "Esc" },
    Fixed { group: "Calculation", label: "Copy the answer when nothing is selected", keys: "Ctrl+C" },
    Fixed { group: "Calculation", label: "Paste a calculation", keys: "Ctrl+V" },
    Fixed { group: "Window", label: "Close Preferences or a dialog", keys: "Esc" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }
}
