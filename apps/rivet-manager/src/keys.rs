//! Everything a key can do in Rivet Manager, each declared once: the menus, the Keyboard page,
//! Quick Actions and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.check_for_updates=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const CHECK: Action = Action::new("check_for_updates", "Check for Updates", "File", "Ctrl+R"); // check-app: allow (its words are action-ID in locales)
pub const UPDATE_ALL: Action = Action::new("update_all", "Update All", "File", ""); // check-app: allow (its words are action-ID in locales)
pub const SETTINGS: Action = standard::PREFERENCES.titled("Settings").group("File"); // check-app: allow (its words are action-ID in locales)
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+W");
pub const QUIT: Action = standard::QUIT;

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const INTRODUCTION: Action = Action::new("introduction", "Introduction", "Help", ""); // check-app: allow (its words are action-ID in locales)
pub const RELEASES_PAGE: Action = Action::new("releases_page", "Releases Page", "Help", ""); // check-app: allow (its words are action-ID in locales)
pub const ABOUT: Action = Action::new("about", "About Rivet Manager", "Help", ""); // check-app: allow (its words are action-ID in locales)

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[CHECK, UPDATE_ALL, SETTINGS, CLOSE_WINDOW, QUIT, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, INTRODUCTION, RELEASES_PAGE, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: "Introduction", label: "Next step", keys: "Enter / Right" },
    Fixed { group: "Introduction", label: "Step back", keys: "Left" },
    Fixed { group: "Introduction", label: "Skip it", keys: "Esc" },
];

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::keys::Keymap;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn ctrl_comma_opens_settings_and_ctrl_w_closes() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&SETTINGS), "Ctrl+,");
        assert_eq!(map.text(&CLOSE_WINDOW), "Ctrl+W");
        assert_eq!(map.text(&CHECK), "Ctrl+R");
    }
}
