//! Everything a key can do in Rivet Disk Jockey, each declared once: the menus, the Keyboard page, Quick
//! Actions and the keys themselves read these (rivet_look::keys, docs/keyboard.md). The ids are
//! written in the settings file (`keys.open=…`), so they never change. A standard action
//! (rivet_menu::standard) keeps its standard key unless its id is in keys-exceptions.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const OPEN: Action = standard::OPEN.titled("Choose Image…");
pub const RELOAD: Action = standard::RELOAD;
pub const QUIT: Action = standard::QUIT;

pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");

pub const SIDEBAR: Action = standard::SIDEBAR.titled("Show Sidebar");

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet Disk Jockey", "Help", "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[OPEN, QUIT, PREFERENCES, RELOAD, SIDEBAR, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: "Window", label: "Close Preferences or a dialog", keys: "Esc" }];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }
}
