//! Everything a key can do in Rivet Calendar, each declared once: the menus, Quick Actions, the
//! Keyboard page and the keys themselves read these (rivet_look::keys). The ids are written in
//! the settings file (`keys.new_event=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const FILE: &str = "File";
const GO: &str = "Go";
const VIEW: &str = "View";
const WINDOW: &str = "Window";

pub const NEW_EVENT: Action = Action::new("new_event", "New Event", FILE, "Ctrl+N, N").browse(); // check-app: allow (its words are action-ID in locales)
pub const NEW_CALENDAR: Action = Action::new("new_calendar", "New Calendar…", FILE, ""); // check-app: allow (its words are action-ID in locales)
pub const SUBSCRIBE: Action = Action::new("subscribe", "Subscribe to a Feed…", FILE, ""); // check-app: allow (its words are action-ID in locales)
pub const IMPORT: Action = Action::new("import", "Import Events…", FILE, ""); // check-app: allow (its words are action-ID in locales)
pub const SYNC: Action = Action::new("sync", "Sync Now", FILE, "F5"); // check-app: allow (its words are action-ID in locales)
pub const SAVE: Action = standard::SAVE;
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+W");
pub const QUIT: Action = standard::QUIT;

pub const FIND: Action = standard::FIND.group(GO);
pub const TODAY: Action = Action::new("today", "Today", GO, "T").browse(); // check-app: allow (its words are action-ID in locales)
pub const LATER: Action = Action::new("later", "Later", GO, "J").browse(); // check-app: allow (its words are action-ID in locales)
pub const EARLIER: Action = Action::new("earlier", "Earlier", GO, "K").browse(); // check-app: allow (its words are action-ID in locales)

pub const DAY: Action = Action::new("view_day", "Day", VIEW, "D").browse(); // check-app: allow (its words are action-ID in locales)
pub const WEEK: Action = Action::new("view_week", "Week", VIEW, "W").browse(); // check-app: allow (its words are action-ID in locales)
pub const MONTH: Action = Action::new("view_month", "Month", VIEW, "M").browse(); // check-app: allow (its words are action-ID in locales)
pub const AGENDA: Action = Action::new("view_agenda", "Agenda", VIEW, "A").browse(); // check-app: allow (its words are action-ID in locales)
pub const SIDEBAR: Action = standard::SIDEBAR;
pub const MENU_BAR: Action = standard::MENU_BAR.group(VIEW);

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS;
pub const PREFERENCES: Action = standard::PREFERENCES;
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS;
pub const ABOUT: Action = Action::new("about", "About Rivet Calendar", WINDOW, ""); // check-app: allow (its words are action-ID in locales)

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[NEW_EVENT, NEW_CALENDAR, SUBSCRIBE, IMPORT, SYNC, SAVE, CLOSE_WINDOW, QUIT, FIND, TODAY, LATER, EARLIER, DAY, WEEK, MONTH, AGENDA, SIDEBAR, MENU_BAR, QUICK_ACTIONS, PREFERENCES, KEYBOARD_SHORTCUTS, ABOUT];

/// The views' actions, in the order the menus list them.
pub const VIEWS: [(crate::settings::View, Action); 4] = [(crate::settings::View::Day, DAY), (crate::settings::View::Week, WEEK), (crate::settings::View::Month, MONTH), (crate::settings::View::Agenda, AGENDA)];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: GO, label: "Earlier or later", keys: "Left / Right" },           // check-app: allow (its words are key-SLUG and keys-SLUG in locales)
    Fixed { group: GO, label: "Move between days in the month", keys: "Arrows" },   // check-app: allow (its words are key-SLUG and keys-SLUG in locales)
    Fixed { group: GO, label: "Open the day's event, or make one", keys: "Enter" }, // check-app: allow (its words are key-SLUG and keys-SLUG in locales)
    Fixed { group: WINDOW, label: "Close the event or a dialog", keys: "Esc" },     // check-app: allow (its words are key-SLUG and keys-SLUG in locales)
    Fixed { group: WINDOW, label: "Delete the open event", keys: "Delete" },        // check-app: allow (its words are key-SLUG and keys-SLUG in locales)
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
    fn j_goes_later_and_k_earlier() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&LATER), "J");
        assert_eq!(map.text(&EARLIER), "K");
        assert_eq!(map.shown(&NEW_EVENT), "Ctrl+N", "the menu shows Ctrl+N");
    }

    #[test]
    fn j_is_later_when_pressed() {
        use eframe::egui::{Event, Key, Modifiers};
        let map = Keymap::new(ALL);
        let mut events = vec![Event::Key { key: Key::J, physical_key: Some(Key::J), pressed: true, repeat: false, modifiers: Modifiers::NONE }];
        assert_eq!(map.take_from(&mut events, Modifiers::NONE, |_| true), vec!["later"]);
    }
}
