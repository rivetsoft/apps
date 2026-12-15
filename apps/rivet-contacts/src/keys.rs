//! Everything a key can do in Rivet Contacts, each declared once: the menus, the Keyboard page,
//! Quick Actions and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.new_contact=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const NEW_CONTACT: Action = Action::new("new_contact", "New Contact", "File", "Ctrl+N");
pub const NEW_BOOK: Action = Action::new("new_address_book", "New Address Book", "File", "");
pub const NEW_GROUP: Action = Action::new("new_group", "New Group", "File", "");
pub const IMPORT: Action = Action::new("import", "Import Contacts…", "File", "");
pub const EXPORT: Action = Action::new("export", "Export Contacts…", "File", "");
pub const QUIT: Action = standard::QUIT;

pub const FIND_DUPLICATES: Action = Action::new("find_duplicates", "Find Duplicates", "Edit", "");
pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");

pub const ACCOUNTS: Action = Action::new("accounts", "Accounts…", "Accounts", "");
pub const SYNC_NOW: Action = Action::new("sync_now", "Sync Now", "Accounts", "");

pub const SIDEBAR: Action = standard::SIDEBAR;
pub const MENU_BAR: Action = standard::MENU_BAR.group("View");

pub const NEXT: Action = Action::new("next_contact", "Next Contact", "Go", "Down, J").browse();
pub const PREVIOUS: Action = Action::new("previous_contact", "Previous Contact", "Go", "Up, K").browse();

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet Contacts", "Help", "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[NEW_CONTACT, NEW_BOOK, NEW_GROUP, IMPORT, EXPORT, QUIT, FIND_DUPLICATES, PREFERENCES, ACCOUNTS, SYNC_NOW, SIDEBAR, MENU_BAR, NEXT, PREVIOUS, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: "Go", label: "Close the editor, clear the search, or go back to the list", keys: "Esc" }];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers};
    use rivet_look::keys::Keymap;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    fn press(key: Key, modifiers: Modifiers) -> Vec<&'static str> {
        let mut events = vec![Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers }];
        Keymap::new(ALL).take_from(&mut events, Modifiers::NONE, |_| true)
    }

    #[test]
    fn j_and_k_move_only_with_no_ctrl_or_alt() {
        assert_eq!(press(Key::J, Modifiers::NONE), vec![NEXT.id]);
        assert_eq!(press(Key::K, Modifiers::NONE), vec![PREVIOUS.id]);
        assert_eq!(press(Key::J, Modifiers::CTRL), Vec::<&str>::new());
        assert_eq!(press(Key::K, Modifiers::ALT), Vec::<&str>::new());
        assert_eq!(press(Key::ArrowDown, Modifiers::NONE), vec![NEXT.id]);
    }
}
