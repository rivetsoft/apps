//! Everything a key can do in Riveting, each declared once: the menus, the tooltips, Quick
//! Actions, the Keyboard page and the keys themselves read these (rivet_look::keys). The ids are
//! written in the settings file (`keys.add_rivet=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const FILE: &str = "File";
const VIEW: &str = "View";
const GO: &str = "Go";
const CHAT: &str = "Chat";

pub const ADD_RIVET: Action = Action::new("add_rivet", "Add a Rivet…", FILE, "Ctrl+N");
pub const NEW_ROOM: Action = Action::new("new_room", "New Room…", FILE, "Ctrl+Shift+N");
pub const INTEGRATIONS: Action = Action::new("integrations", "Integrations…", FILE, "");
pub const QUIT: Action = standard::QUIT;

pub const SHOW_CHAT: Action = Action::new("view_chat", "Chat", VIEW, "Ctrl+1");
pub const SHOW_BOARD: Action = Action::new("view_board", "Board", VIEW, "Ctrl+2");
pub const SHOW_MEMORIES: Action = Action::new("view_memories", "Memories", VIEW, "Ctrl+3");
pub const SHOW_FILES: Action = Action::new("view_files", "Files", VIEW, "Ctrl+4");
pub const SHOW_ROUTINES: Action = Action::new("view_routines", "Routines", VIEW, "Ctrl+5");
pub const SIDEBAR: Action = standard::SIDEBAR;
pub const MENU_BAR: Action = standard::MENU_BAR.group(VIEW);

pub const PREVIOUS_CONVERSATION: Action = Action::new("previous_conversation", "Previous Conversation", GO, "Alt+Up, Ctrl+PgUp");
pub const NEXT_CONVERSATION: Action = Action::new("next_conversation", "Next Conversation", GO, "Alt+Down, Ctrl+PgDn");
pub const SEARCH: Action = standard::FIND.titled("Search").group(GO);

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const PREFERENCES: Action = standard::PREFERENCES;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;
pub const ABOUT: Action = Action::new("about", "About Riveting", "Window", "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[ADD_RIVET, NEW_ROOM, INTEGRATIONS, QUIT, SHOW_CHAT, SHOW_BOARD, SHOW_MEMORIES, SHOW_FILES, SHOW_ROUTINES, SIDEBAR, MENU_BAR, PREVIOUS_CONVERSATION, NEXT_CONVERSATION, SEARCH, QUICK_ACTIONS, PREFERENCES, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: CHAT, label: "Step through your messages", keys: "Ctrl+Up / Ctrl+Down" },
    Fixed { group: CHAT, label: "Stop the answer", keys: "Esc" },
    Fixed { group: CHAT, label: "Copy or paste in a terminal", keys: "Ctrl+Shift+C / Ctrl+Shift+V" },
    Fixed { group: "Window", label: "Open the menus on the panel", keys: "F10" },
];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers};
    use rivet_look::keys::Keymap;

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn ctrl_page_keys_move_between_conversations() {
        let map = Keymap::new(ALL);
        let mut events = vec![Event::Key { key: Key::PageUp, physical_key: Some(Key::PageUp), pressed: true, repeat: false, modifiers: Modifiers::COMMAND }];
        assert_eq!(map.take_from(&mut events, Modifiers::COMMAND, |_| true), vec!["previous_conversation"]);
        assert_eq!(map.text(&NEXT_CONVERSATION), "Alt+Down, Ctrl+PgDn");
        assert_eq!(map.text(&SIDEBAR), "F9");
        assert_eq!(map.text(&QUIT), "Ctrl+Q");
    }
}
