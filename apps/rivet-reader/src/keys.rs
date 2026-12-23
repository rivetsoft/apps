//! Everything a key can do in Rivet Reader, each declared once: the menus, Quick Actions, the
//! Keyboard page and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.print=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const FILE: &str = "File";
const EDIT: &str = "Edit";
const VIEW: &str = "View";
const GO: &str = "Go";
const WINDOW: &str = "Window";

pub const OPEN: Action = standard::OPEN.titled("Open…"); // check-app: allow (its words are action-ID in locales)
pub const PRINT: Action = Action::new("print", "Print…", FILE, "Ctrl+P"); // check-app: allow (its words are action-ID in locales)
pub const PROPERTIES: Action = standard::PROPERTIES;
pub const QUIT: Action = standard::QUIT;

pub const SELECT_ALL: Action = standard::SELECT_ALL.titled("Select the Page's Text"); // check-app: allow (its words are action-ID in locales)
pub const FIND: Action = standard::FIND;
pub const FIND_NEXT: Action = standard::FIND_NEXT;
pub const FIND_PREVIOUS: Action = standard::FIND_PREVIOUS;
pub const PREFERENCES: Action = standard::PREFERENCES.group(EDIT);

pub const SIDEBAR: Action = standard::SIDEBAR;
pub const SINGLE_PAGE: Action = Action::new("single_page", "Single Page", VIEW, "");
pub const STATUS_BAR: Action = Action::new("status_bar", "Status Bar", VIEW, "");
pub const DARK_PAGES: Action = Action::new("dark_pages", "Dark Pages", VIEW, "");
pub const FIT_WIDTH: Action = Action::new("fit_width", "Fit Width", VIEW, "Ctrl+0");
pub const ACTUAL_SIZE: Action = Action::new("actual_size", "Actual Size", VIEW, "Ctrl+1");
pub const FIT_PAGE: Action = Action::new("fit_page", "Fit Page", VIEW, "Ctrl+2");
pub const ZOOM_IN: Action = standard::ZOOM_IN;
pub const ZOOM_OUT: Action = standard::ZOOM_OUT;
pub const ROTATE_RIGHT: Action = Action::new("rotate_right", "Rotate Right", VIEW, "Ctrl+R");
pub const ROTATE_LEFT: Action = Action::new("rotate_left", "Rotate Left", VIEW, "Ctrl+Shift+R");
pub const FULL_SCREEN: Action = standard::FULL_SCREEN;
pub const MENU_BAR: Action = standard::MENU_BAR.titled("Show Menu Bar").group(VIEW); // check-app: allow (its words are action-ID in locales)

pub const FIRST: Action = Action::new("first_page", "First Page", GO, "Home, Ctrl+Home").browse();
pub const LAST: Action = Action::new("last_page", "Last Page", GO, "End, Ctrl+End").browse();
pub const BACK: Action = standard::BACK;

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;
pub const ABOUT: Action = Action::new("about", "About Rivet Reader", WINDOW, "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    OPEN,
    PRINT,
    PROPERTIES,
    QUIT,
    SELECT_ALL,
    FIND,
    FIND_NEXT,
    FIND_PREVIOUS,
    PREFERENCES,
    SIDEBAR,
    SINGLE_PAGE,
    STATUS_BAR,
    DARK_PAGES,
    FIT_WIDTH,
    ACTUAL_SIZE,
    FIT_PAGE,
    ZOOM_IN,
    ZOOM_OUT,
    ROTATE_RIGHT,
    ROTATE_LEFT,
    FULL_SCREEN,
    MENU_BAR,
    FIRST,
    LAST,
    BACK,
    QUICK_ACTIONS,
    KEYBOARD_SHORTCUTS,
    ABOUT,
];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: EDIT, label: "Copy the selected text", keys: "Ctrl+C" },
    Fixed { group: EDIT, label: "Next or previous match, in the find box", keys: "Enter / Shift+Enter" },
    Fixed { group: EDIT, label: "Close the find bar, or clear the selection", keys: "Esc" },
    Fixed { group: GO, label: "Next or previous page", keys: "Right / Left" },
    Fixed { group: GO, label: "Scroll", keys: "Down / Up" },
    Fixed { group: GO, label: "Scroll a screen", keys: "PgDn / PgUp, Space / Shift+Space" },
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

    fn press(key: Key, modifiers: Modifiers) -> Vec<&'static str> {
        let mut events = vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }];
        Keymap::new(ALL).take_from(&mut events, modifiers, |_| true)
    }

    #[test]
    fn shifted_keys_are_not_their_plain_ones() {
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        assert_eq!(press(Key::P, cs), ["quick_actions"], "Ctrl+Shift+P is Quick Actions, not Print");
        assert_eq!(press(Key::P, Modifiers::COMMAND), ["print"]);
        assert_eq!(press(Key::R, cs), ["rotate_left"]);
        assert_eq!(press(Key::R, Modifiers::COMMAND), ["rotate_right"]);
    }

    #[test]
    fn f3_finds_the_next_match_and_shift_f3_the_previous() {
        assert_eq!(press(Key::F3, Modifiers::NONE), ["find_next"]);
        assert_eq!(press(Key::F3, Modifiers::SHIFT), ["find_previous"]);
        assert_eq!(press(Key::F11, Modifiers::NONE), ["full_screen"]);
    }
}
