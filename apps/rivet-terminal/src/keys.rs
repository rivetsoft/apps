//! Everything a key can do in Rivet Terminal, each declared once: the menus, All Commands, the
//! Keyboard page and the keys themselves read these (rivet_look::keys). Terminal adds Shift to
//! every Ctrl key, so plain Ctrl and a letter always reach the program in the terminal. The ids
//! are written in the settings file (`keys.new_tab=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

const TABS: &str = "Tabs and panes";
const TEXT: &str = "Text";
const WINDOW: &str = "Window";

pub const NEW_TAB: Action = standard::NEW_TAB.keys("Ctrl+Shift+T").group(TABS);
pub const NEW_PANE: Action = standard::NEW_PANE.group(TABS);
pub const NEW_WINDOW: Action = standard::NEW_WINDOW.group(TABS);
pub const CLOSE_PANE: Action = standard::CLOSE_PANE.group(TABS);
pub const CLOSE_TAB: Action = standard::CLOSE_TAB.keys("").group(TABS);
pub const CLOSE_WINDOW: Action = standard::CLOSE_WINDOW.keys("Ctrl+Shift+Q").group(TABS);
pub const QUIT: Action = standard::QUIT.keys("").group(TABS);
pub const NEXT_TAB: Action = standard::NEXT_TAB.keys("Ctrl+Shift+Right, Ctrl+Tab, Ctrl+PgDn").group(TABS);
pub const PREVIOUS_TAB: Action = standard::PREVIOUS_TAB.keys("Ctrl+Shift+Left, Ctrl+Shift+Tab, Ctrl+PgUp").group(TABS);
pub const MOVE_TAB_RIGHT: Action = standard::MOVE_TAB_RIGHT.keys("Ctrl+Shift+PgDn, Ctrl+Shift+.").group(TABS);
pub const MOVE_TAB_LEFT: Action = standard::MOVE_TAB_LEFT.keys("Ctrl+Shift+PgUp, Ctrl+Shift+,").group(TABS);
pub const NEXT_PANE: Action = standard::NEXT_PANE.keys("Ctrl+Shift+]").group(TABS);
pub const PREVIOUS_PANE: Action = standard::PREVIOUS_PANE.keys("Ctrl+Shift+[").group(TABS);
pub const MOVE_PANE_FORWARD: Action = standard::MOVE_PANE_FORWARD.group(TABS);
pub const MOVE_PANE_BACK: Action = standard::MOVE_PANE_BACK.group(TABS);
pub const NEXT_LAYOUT: Action = Action::new("next_layout", "Next Layout", TABS, "Ctrl+Shift+L");
pub const ZOOM_PANE: Action = Action::new("zoom_pane", "Zoom Pane", TABS, "Ctrl+Shift+Z");

pub const COPY: Action = Action::new("copy", "Copy", TEXT, "Ctrl+Shift+C");
pub const PASTE: Action = Action::new("paste", "Paste", TEXT, "Ctrl+Shift+V, Shift+Insert");
pub const SELECT_ALL: Action = standard::SELECT_ALL.keys("Ctrl+Shift+A").group(TEXT);
pub const FIND: Action = standard::FIND.keys("Ctrl+Shift+F").titled("Find in Scrollback").group(TEXT);
pub const CLEAR_SCROLLBACK: Action = Action::new("clear_scrollback", "Clear Scrollback", TEXT, "Ctrl+Shift+K");
pub const SCROLL_LINE_UP: Action = Action::new("scroll_line_up", "Scroll Up a Line", TEXT, "Ctrl+Shift+Up");
pub const SCROLL_LINE_DOWN: Action = Action::new("scroll_line_down", "Scroll Down a Line", TEXT, "Ctrl+Shift+Down");
pub const SCROLL_PAGE_UP: Action = Action::new("scroll_page_up", "Scroll Up a Page", TEXT, "Shift+PgUp");
pub const SCROLL_PAGE_DOWN: Action = Action::new("scroll_page_down", "Scroll Down a Page", TEXT, "Shift+PgDn");
pub const SCROLL_TOP: Action = Action::new("scroll_top", "Scroll to the Top", TEXT, "Ctrl+Shift+Home");
pub const SCROLL_BOTTOM: Action = Action::new("scroll_bottom", "Scroll to the Bottom", TEXT, "Ctrl+Shift+End");
pub const BIGGER: Action = standard::ZOOM_IN.keys("Ctrl+Shift+=, Ctrl+Shift++").titled("Bigger Text").group(TEXT);
pub const SMALLER: Action = standard::ZOOM_OUT.keys("Ctrl+Shift+-").titled("Smaller Text").group(TEXT);
pub const USUAL_SIZE: Action = standard::ZOOM_RESET.keys("Ctrl+Shift+Backspace").titled("Usual Text Size").group(TEXT);

pub const ALL_COMMANDS: Action = standard::QUICK_ACTIONS.titled("All Commands").group(WINDOW);
pub const PREFERENCES: Action = standard::PREFERENCES.group(WINDOW);
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.keys("Ctrl+Shift+?").group(WINDOW);
pub const MENU_BAR: Action = standard::MENU_BAR.keys("Ctrl+Shift+M").group(WINDOW);
pub const FULL_SCREEN: Action = standard::FULL_SCREEN.keys("Ctrl+Shift+F11").group(WINDOW);
pub const COLOR_THEME: Action = Action::new("color_theme", "Color Theme…", WINDOW, "");

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    NEW_TAB,
    NEW_PANE,
    NEW_WINDOW,
    CLOSE_PANE,
    CLOSE_TAB,
    CLOSE_WINDOW,
    QUIT,
    NEXT_TAB,
    PREVIOUS_TAB,
    MOVE_TAB_RIGHT,
    MOVE_TAB_LEFT,
    NEXT_PANE,
    PREVIOUS_PANE,
    MOVE_PANE_FORWARD,
    MOVE_PANE_BACK,
    NEXT_LAYOUT,
    ZOOM_PANE,
    COPY,
    PASTE,
    SELECT_ALL,
    FIND,
    CLEAR_SCROLLBACK,
    SCROLL_LINE_UP,
    SCROLL_LINE_DOWN,
    SCROLL_PAGE_UP,
    SCROLL_PAGE_DOWN,
    SCROLL_TOP,
    SCROLL_BOTTOM,
    BIGGER,
    SMALLER,
    USUAL_SIZE,
    ALL_COMMANDS,
    PREFERENCES,
    KEYBOARD_SHORTCUTS,
    MENU_BAR,
    FULL_SCREEN,
    COLOR_THEME,
];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: TEXT, label: "Open a link", keys: "Ctrl+click" }, Fixed { group: TEXT, label: "Select a word / a line", keys: "Double / triple click" }];

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers};
    use rivet_look::keys::{Chord, Keymap};

    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(ALL), Vec::<String>::new());
    }

    #[test]
    fn ctrl_and_a_letter_always_has_shift() {
        for a in ALL {
            for c in rivet_look::keys::parse_list(a.keys).unwrap() {
                assert!(!c.ctrl_letter(), "{}: {c}", a.id);
            }
        }
    }

    #[test]
    fn ctrl_shift_q_closes_the_window() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&CLOSE_WINDOW), "Ctrl+Shift+Q");
        assert_eq!(map.text(&CLOSE_TAB), "");
    }

    fn press(key: Key, physical: Key, modifiers: Modifiers) -> Vec<&'static str> {
        let mut events = vec![Event::Key { key, physical_key: Some(physical), pressed: true, repeat: false, modifiers }];
        Keymap::new(ALL).take_from(&mut events, Modifiers::NONE, |_| true)
    }

    const CS: Modifiers = Modifiers { ctrl: true, shift: true, alt: false, mac_cmd: false, command: true };

    #[test]
    fn layouts_reach_the_right_action() {
        // AZERTY: A sits where QWERTY has Q (apps#507).
        assert_eq!(press(Key::A, Key::Q, CS), vec!["select_all"]);
        // QWERTZ: Y sits where QWERTY has Z, and Y is no key of Terminal's.
        assert!(press(Key::Y, Key::Z, CS).is_empty());
        // US: Ctrl+Shift+] types "}", and Ctrl+Shift+= types "+".
        assert_eq!(press(Key::CloseCurlyBracket, Key::CloseBracket, CS), vec!["next_pane"]);
        assert_eq!(press(Key::Plus, Key::Equals, CS), vec!["zoom_in"]);
        assert_eq!(press(Key::Questionmark, Key::Slash, CS), vec!["keyboard_shortcuts"]);
        assert_eq!(press(Key::Tab, Key::Tab, Modifiers::COMMAND), vec!["next_tab"]);
        // Plain Ctrl and a letter is the program's.
        assert!(press(Key::T, Key::T, Modifiers::COMMAND).is_empty());
    }

    #[test]
    fn a_plus_key_makes_text_bigger_wherever_it_is() {
        // Dvorak: the = and + key sits where QWERTY has ].
        assert_eq!(press(Key::Plus, Key::CloseBracket, CS), vec!["zoom_in"]);
        // A Rivet's computer asked for ctrl+shift+plus: a key with no place.
        let mut events = vec![Event::Key { key: Key::Plus, physical_key: None, pressed: true, repeat: false, modifiers: CS }];
        assert_eq!(Keymap::new(ALL).take_from(&mut events, Modifiers::NONE, |_| true), vec!["zoom_in"]);
    }

    /// Ctrl+Shift and the key at US `place` on a real `layout`, egui naming it `typed`.
    fn on(layout: &str, variant: &str, typed: Key, place: Key) -> Vec<&'static str> {
        let layout = rivet_look::keys::layout::Layout::from_names(layout, variant).expect("the layout compiles (libxkbcommon and xkeyboard-config)");
        let mut events = vec![Event::Key { key: typed, physical_key: Some(place), pressed: true, repeat: false, modifiers: CS }];
        Keymap::new(ALL).take_from_on(Some(&layout), &mut events, Modifiers::NONE, |_| true, |_, _| true)
    }

    #[test]
    fn symbol_keys_follow_the_layout() {
        // US, as before.
        assert_eq!(on("us", "", Key::Plus, Key::Equals), vec!["zoom_in"]);
        assert_eq!(on("us", "", Key::Minus, Key::Minus), vec!["zoom_out"]);
        assert_eq!(on("us", "", Key::CloseCurlyBracket, Key::CloseBracket), vec!["next_pane"]);
        assert_eq!(on("us", "", Key::Period, Key::Period), vec!["move_tab_right"]);
        assert_eq!(on("us", "", Key::Comma, Key::Comma), vec!["move_tab_left"]);
        assert_eq!(on("us", "", Key::Questionmark, Key::Slash), vec!["keyboard_shortcuts"]);
        assert_eq!(on("us", "", Key::T, Key::T), vec!["new_tab"]);
        // German: + at US ] (Shift "*"), - at US / (Shift "_"), . and , where US has them.
        assert_eq!(on("de", "", Key::CloseBracket, Key::CloseBracket), vec!["zoom_in"]);
        assert_eq!(on("de", "", Key::Slash, Key::Slash), vec!["zoom_out"]);
        assert_eq!(on("de", "", Key::Colon, Key::Period), vec!["move_tab_right"]);
        assert_eq!(on("de", "", Key::Semicolon, Key::Comma), vec!["move_tab_left"]);
        assert_eq!(on("de", "", Key::Z, Key::Y), vec!["zoom_pane"]);
        // French: - at US 6 (Shift "6"), = at US = (Shift "+"), ; and , at US , and M.
        assert_eq!(on("fr", "", Key::Num6, Key::Num6), vec!["zoom_out"]);
        assert_eq!(on("fr", "", Key::Plus, Key::Equals), vec!["zoom_in"]);
        assert_eq!(on("fr", "", Key::Questionmark, Key::M), vec!["move_tab_left"]);
        assert_eq!(on("fr", "", Key::A, Key::Q), vec!["select_all"]);
        // Russian: . at US / (Shift ","), and letters by their US place.
        assert_eq!(on("ru", "", Key::Comma, Key::Slash), vec!["move_tab_right"]);
        assert_eq!(on("ru", "", Key::C, Key::C), vec!["copy"]);
        assert_eq!(on("us,ru", "", Key::C, Key::C), vec!["copy"]);
        assert_eq!(on("ru", "", Key::Minus, Key::Minus), vec!["zoom_out"]);
        // Dvorak: - at US ' (Shift "_"), , at US W (Shift "<"), = at US ] (Shift "+").
        assert_eq!(on("us", "dvorak", Key::Quote, Key::Quote), vec!["zoom_out"]);
        assert_eq!(on("us", "dvorak", Key::W, Key::W), vec!["move_tab_left"]);
        assert_eq!(on("us", "dvorak", Key::E, Key::E), vec!["move_tab_right"]);
        assert_eq!(on("us", "dvorak", Key::Plus, Key::CloseBracket), vec!["zoom_in"]);
        assert_eq!(on("us", "dvorak", Key::C, Key::I), vec!["copy"]);
    }

    #[test]
    fn the_terminal_refuses_ctrl_and_a_letter() {
        let map = Keymap::new(ALL).ctrl_needs_shift();
        assert!(map.refusal(&COPY, &Chord::parse("Ctrl+C").unwrap()).is_some());
        assert!(map.refusal(&COPY, &Chord::parse("Ctrl+Shift+Y").unwrap()).is_none());
    }
}
