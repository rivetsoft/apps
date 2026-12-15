//! Everything a key can do in Rivet Mail, each declared once: the menus, the toolbar's tips,
//! Quick Actions, the Keyboard page and the keys themselves read these (rivet_look::keys). The
//! ids are written in the settings file (`keys.archive=…`), so they never change. The letter
//! keys (`browse()`) work while no field has the keyboard; the writing keys (`text()`) while a
//! message is being written.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const FILE: &str = "File";
const MESSAGE: &str = "Message";
const GO: &str = "Go";
const VIEW: &str = "View";
const TABS: &str = "Tabs";
const PANES: &str = "Panes";
const WRITING: &str = "Writing";
const WINDOW: &str = "Window";

pub const NEW_MESSAGE: Action = Action::new("new_message", "New Message", FILE, "Ctrl+N");
pub const CHECK_MAIL: Action = Action::new("check_mail", "Check for Mail", FILE, "F5");
pub const ACCOUNTS: Action = Action::new("accounts", "Accounts…", FILE, "");
pub const ADD_ACCOUNT: Action = Action::new("add_account", "Add Account…", FILE, "");
pub const REMOVE_ACCOUNT: Action = Action::new("remove_account", "Remove Account…", FILE, "");
pub const QUIT: Action = standard::QUIT;

pub const SELECT_ALL: Action = standard::SELECT_ALL;
pub const SEARCH: Action = standard::FIND.titled("Search");

pub const REPLY: Action = Action::new("reply", "Reply", MESSAGE, "Ctrl+R").browse();
pub const REPLY_ALL: Action = Action::new("reply_all", "Reply to All", MESSAGE, "Ctrl+Shift+R").browse();
pub const FORWARD: Action = Action::new("forward", "Forward", MESSAGE, "Ctrl+L, Ctrl+Shift+F").browse();
pub const ARCHIVE: Action = Action::new("archive", "Archive", MESSAGE, "E, A").browse();
pub const DELETE: Action = Action::new("delete", "Delete", MESSAGE, "#, Delete").browse();
pub const MOVE: Action = Action::new("move", "Move To…", MESSAGE, "V").browse();
pub const MARK_READ: Action = Action::new("mark_read", "Mark as Read", MESSAGE, "Shift+I").browse();
pub const MARK_UNREAD: Action = Action::new("mark_unread", "Mark as Unread", MESSAGE, "Shift+U").browse();
pub const STAR: Action = Action::new("star", "Star or Unstar", MESSAGE, "S").browse();
pub const JUNK: Action = Action::new("junk", "Junk or Not Junk", MESSAGE, "!").browse();
pub const PICK: Action = Action::new("pick", "Pick or Unpick", MESSAGE, "Space, X").browse();

pub const NEXT_CONVERSATION: Action = Action::new("next_conversation", "Next Conversation", GO, "J").browse();
pub const PREVIOUS_CONVERSATION: Action = Action::new("previous_conversation", "Previous Conversation", GO, "K").browse();

pub const SIDEBAR: Action = standard::SIDEBAR;
pub const MENU_BAR: Action = standard::MENU_BAR.group(VIEW);
pub const CUSTOMIZE_TOOLBAR: Action = Action::new("customize_toolbar", "Customize Toolbar…", VIEW, "");

pub const NEXT_TAB: Action = standard::NEXT_TAB;
pub const PREVIOUS_TAB: Action = standard::PREVIOUS_TAB;
pub const CLOSE_TAB: Action = standard::CLOSE_TAB;
pub const REOPEN_TAB: Action = standard::REOPEN_TAB;
pub const TAB_1: Action = Action::new("tab_1", "Go to Tab 1", TABS, "Alt+1");
pub const TAB_2: Action = Action::new("tab_2", "Go to Tab 2", TABS, "Alt+2");
pub const TAB_3: Action = Action::new("tab_3", "Go to Tab 3", TABS, "Alt+3");
pub const TAB_4: Action = Action::new("tab_4", "Go to Tab 4", TABS, "Alt+4");
pub const TAB_5: Action = Action::new("tab_5", "Go to Tab 5", TABS, "Alt+5");
pub const TAB_6: Action = Action::new("tab_6", "Go to Tab 6", TABS, "Alt+6");
pub const TAB_7: Action = Action::new("tab_7", "Go to Tab 7", TABS, "Alt+7");
pub const TAB_8: Action = Action::new("tab_8", "Go to Tab 8", TABS, "Alt+8");
pub const TAB_9: Action = Action::new("tab_9", "Go to Tab 9", TABS, "Alt+9");
/// Go to Tab 1 to 9, in order.
pub const TABS_BY_NUMBER: [Action; 9] = [TAB_1, TAB_2, TAB_3, TAB_4, TAB_5, TAB_6, TAB_7, TAB_8, TAB_9];

pub const SPLIT: Action = Action::new("split", "Split", PANES, "");
pub const CLOSE_PANE: Action = standard::CLOSE_PANE;
pub const NEXT_PANE: Action = standard::NEXT_PANE;
pub const PREVIOUS_PANE: Action = standard::PREVIOUS_PANE;

pub const SEND: Action = Action::new("send", "Send", WRITING, "Ctrl+Enter").text();
pub const BOLD: Action = Action::new("bold", "Bold", WRITING, "Ctrl+B").text();
pub const ITALIC: Action = Action::new("italic", "Italic", WRITING, "Ctrl+I").text();
pub const LINK: Action = Action::new("link", "Link", WRITING, "Ctrl+K").text();
pub const BULLETS: Action = Action::new("bullets", "Bulleted List", WRITING, "Ctrl+Shift+8").text();
pub const NUMBERED: Action = Action::new("numbered", "Numbered List", WRITING, "Ctrl+Shift+7").text();
pub const QUOTE: Action = Action::new("quote", "Quote", WRITING, "Ctrl+Shift+9").text();

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const PREFERENCES: Action = standard::PREFERENCES;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;
pub const ABOUT: Action = Action::new("about", "About Rivet Mail", WINDOW, "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    NEW_MESSAGE,
    CHECK_MAIL,
    ACCOUNTS,
    ADD_ACCOUNT,
    REMOVE_ACCOUNT,
    QUIT,
    SELECT_ALL,
    SEARCH,
    REPLY,
    REPLY_ALL,
    FORWARD,
    ARCHIVE,
    DELETE,
    MOVE,
    MARK_READ,
    MARK_UNREAD,
    STAR,
    JUNK,
    PICK,
    NEXT_CONVERSATION,
    PREVIOUS_CONVERSATION,
    SIDEBAR,
    MENU_BAR,
    CUSTOMIZE_TOOLBAR,
    NEXT_TAB,
    PREVIOUS_TAB,
    CLOSE_TAB,
    REOPEN_TAB,
    TAB_1,
    TAB_2,
    TAB_3,
    TAB_4,
    TAB_5,
    TAB_6,
    TAB_7,
    TAB_8,
    TAB_9,
    SPLIT,
    CLOSE_PANE,
    NEXT_PANE,
    PREVIOUS_PANE,
    SEND,
    BOLD,
    ITALIC,
    LINK,
    BULLETS,
    NUMBERED,
    QUOTE,
    QUICK_ACTIONS,
    PREFERENCES,
    KEYBOARD_SHORTCUTS,
    ABOUT,
];

/// The writing keys and the formatting they put in.
pub const FORMATS: [(Action, rivet_md::format::Fmt); 6] = [(BOLD, rivet_md::format::Fmt::Bold), (ITALIC, rivet_md::format::Fmt::Italic), (LINK, rivet_md::format::Fmt::Link), (BULLETS, rivet_md::format::Fmt::Bullet), (NUMBERED, rivet_md::format::Fmt::Numbered), (QUOTE, rivet_md::format::Fmt::Quote)];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: GO, label: "Next or previous conversation", keys: "Down / Up" },
    Fixed { group: MESSAGE, label: "Pick a range of conversations", keys: "Shift+Up / Down" },
    Fixed { group: MESSAGE, label: "Clear the picks", keys: "Esc" },
    Fixed { group: TABS, label: "Open a conversation in a new tab", keys: "Middle-click" },
];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers};
    use rivet_look::keys::{Keymap, Scope};

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    fn press(map: &Keymap, key: Key, physical: Key, modifiers: Modifiers) -> Vec<&'static str> {
        let mut events = vec![Event::Key { key, physical_key: Some(physical), pressed: true, repeat: false, modifiers }];
        map.take_from(&mut events, modifiers, |s| s != Scope::Text)
    }

    #[test]
    fn alt_and_a_digit_goes_to_a_tab_and_ctrl_and_a_digit_does_not() {
        let map = Keymap::new(ALL);
        assert_eq!(press(&map, Key::Num2, Key::Num2, Modifiers::ALT), vec!["tab_2"]);
        assert_eq!(press(&map, Key::Num2, Key::Num2, Modifiers::COMMAND), Vec::<&str>::new());
        assert_eq!(map.text(&TAB_9), "Alt+9");
    }

    #[test]
    fn ctrl_z_on_azerty_never_closes_the_tab() {
        let map = Keymap::new(ALL);
        assert_eq!(press(&map, Key::Z, Key::W, Modifiers::COMMAND), Vec::<&str>::new());
        assert_eq!(press(&map, Key::W, Key::Z, Modifiers::COMMAND), vec!["close_tab"]);
    }

    #[test]
    fn the_unshown_keys_are_shown() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&FORWARD), "Ctrl+L, Ctrl+Shift+F");
        assert_eq!(map.text(&ARCHIVE), "E, A");
        assert_eq!(map.text(&DELETE), "#, Delete");
        assert_eq!(map.text(&PICK), "Space, X");
    }
}
