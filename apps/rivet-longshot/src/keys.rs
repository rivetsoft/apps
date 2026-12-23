//! Everything a key can do in Rivet Long Shot, each declared once: the menus, the toolbar's
//! tips, Quick Actions, the Keyboard page and the keys themselves read these (rivet_look::keys).
//! The ids are written in the settings file (`keys.turn_left=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const FILE: &str = "File";
const EDIT: &str = "Edit";
const VIEW: &str = "View";
const WINDOW: &str = "Window";

pub const OPEN: Action = standard::OPEN.titled("Open…"); // check-app: allow (its words are action-ID in locales)
pub const OPEN_FOLDER: Action = standard::OPEN_FOLDER.titled("Open Folder…"); // check-app: allow (its words are action-ID in locales)
pub const SAVE: Action = standard::SAVE.titled("Save the Turned Picture"); // check-app: allow (its words are action-ID in locales)
pub const SAVE_COPY: Action = standard::SAVE_AS.titled("Save a Copy…"); // check-app: allow (its words are action-ID in locales)
pub const WALLPAPER: Action = Action::new("set_wallpaper", "Set as Wallpaper", FILE, "");
pub const TRASH: Action = standard::TRASH.group(FILE);
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+W");
pub const QUIT: Action = standard::QUIT;

pub const TURN_LEFT: Action = Action::new("turn_left", "Turn Left", EDIT, "Shift+R").browse();
pub const TURN_RIGHT: Action = Action::new("turn_right", "Turn Right", EDIT, "R").browse();
pub const FLIP_ACROSS: Action = Action::new("flip_across", "Flip Across", EDIT, "H").browse();
pub const FLIP_DOWN: Action = Action::new("flip_down", "Flip Top to Bottom", EDIT, "V").browse();
pub const PREFERENCES: Action = standard::PREFERENCES.group(EDIT);

pub const PREVIOUS: Action = Action::new("previous", "Previous", VIEW, "Left, PgUp, Backspace").browse();
pub const NEXT: Action = Action::new("next", "Next", VIEW, "Right, PgDn, Space").browse();
pub const FIRST: Action = Action::new("first", "First Picture", VIEW, "Home").browse();
pub const LAST: Action = Action::new("last", "Last Picture", VIEW, "End").browse();
pub const ZOOM_IN: Action = standard::ZOOM_IN.keys("+, =, Ctrl++, Ctrl+=").browse();
pub const ZOOM_OUT: Action = standard::ZOOM_OUT.keys("-, Ctrl+-").browse();
pub const FIT: Action = Action::new("fit", "Fit the Window", VIEW, "0, Ctrl+0").browse();
pub const ACTUAL_SIZE: Action = Action::new("actual_size", "Actual Size", VIEW, "1, Ctrl+1").browse();
pub const DETAILS: Action = Action::new("details", "Details", VIEW, "I").browse();
pub const STRIP: Action = Action::new("strip", "Strip of Pictures", VIEW, "");
pub const FULL_SCREEN: Action = standard::FULL_SCREEN.keys("F11, F").titled("Full Screen").browse(); // check-app: allow (rivet-look's action-full_screen has these words)
pub const SLIDESHOW: Action = Action::new("slideshow", "Slideshow", VIEW, "F5").browse();
pub const MENU_BAR: Action = standard::MENU_BAR.group(VIEW);

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;
pub const ABOUT: Action = Action::new("about", "About Rivet Long Shot", WINDOW, "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] =
    &[OPEN, OPEN_FOLDER, SAVE, SAVE_COPY, WALLPAPER, TRASH, CLOSE_WINDOW, QUIT, TURN_LEFT, TURN_RIGHT, FLIP_ACROSS, FLIP_DOWN, PREFERENCES, PREVIOUS, NEXT, FIRST, LAST, ZOOM_IN, ZOOM_OUT, FIT, ACTUAL_SIZE, DETAILS, STRIP, FULL_SCREEN, SLIDESHOW, MENU_BAR, QUICK_ACTIONS, KEYBOARD_SHORTCUTS, ABOUT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: FILE, label: "Copy the picture", keys: "Ctrl+C" }, Fixed { group: VIEW, label: "Pause the slideshow", keys: "Space" }, Fixed { group: VIEW, label: "Leave the slideshow or full screen", keys: "Esc" }];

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
        Keymap::new(ALL).take_from(&mut events, modifiers, |_| true)
    }

    #[test]
    fn shift_r_turns_left_and_r_right() {
        assert_eq!(press(Key::R, Modifiers::SHIFT), vec!["turn_left"]);
        assert_eq!(press(Key::R, Modifiers::NONE), vec!["turn_right"]);
    }

    #[test]
    fn zoom_works_with_and_without_ctrl() {
        assert_eq!(press(Key::Equals, Modifiers::NONE), vec!["zoom_in"]);
        assert_eq!(press(Key::Plus, Modifiers::SHIFT), vec!["zoom_in"]);
        assert_eq!(press(Key::Equals, Modifiers::COMMAND), vec!["zoom_in"]);
        assert_eq!(press(Key::Minus, Modifiers::NONE), vec!["zoom_out"]);
        assert_eq!(press(Key::Num0, Modifiers::COMMAND), vec!["fit"]);
    }
}
