//! Everything a key can do in Rivet Color, each declared once: the menus, the Keyboard page,
//! Quick Actions and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.pick=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const PICK: Action = Action::new("pick", "Pick from Screen", "Color", "P").browse(); // check-app: allow (its words are action-ID in locales)
pub const COPY: Action = Action::new("copy", "Copy", "Color", "Ctrl+C").browse(); // check-app: allow (its words are action-ID in locales)
pub const QUIT: Action = standard::QUIT.keys("Ctrl+Q, Ctrl+W").group("Color");

pub const NEW_PALETTE: Action = Action::new("new_palette", "New Palette", "Edit", ""); // check-app: allow (its words are action-ID in locales)
pub const RENAME_PALETTE: Action = Action::new("rename_palette", "Rename Palette…", "Edit", ""); // check-app: allow (its words are action-ID in locales)
pub const DELETE_PALETTE: Action = Action::new("delete_palette", "Delete Palette…", "Edit", ""); // check-app: allow (its words are action-ID in locales)
pub const CLEAR_HISTORY: Action = Action::new("clear_history", "Clear History…", "Edit", ""); // check-app: allow (its words are action-ID in locales)
pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");

pub const MENU_BAR: Action = standard::MENU_BAR.group("View");

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet Color", "Help", ""); // check-app: allow (its words are action-ID in locales)

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[PICK, COPY, QUIT, NEW_PALETTE, RENAME_PALETTE, DELETE_PALETTE, CLEAR_HISTORY, PREFERENCES, MENU_BAR, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: "Color", label: "Show a color code pasted in", keys: "Ctrl+V" }, Fixed { group: "Color", label: "Move a slider", keys: "Arrow keys" }, Fixed { group: "Color", label: "Stop picking", keys: "Esc" }];

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_look::keys::{Chord, Keymap};

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn ctrl_w_and_ctrl_q_both_close() {
        let map = Keymap::new(ALL);
        assert_eq!(map.shown(&QUIT), "Ctrl+Q");
        assert!(map.keys(&QUIT).contains(&Chord::parse("Ctrl+W").unwrap()));
        assert_eq!(map.text(&KEYBOARD_SHORTCUTS), "F1, Ctrl+?");
    }
}
