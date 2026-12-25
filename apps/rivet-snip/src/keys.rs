//! Everything a key can do in Rivet Snip, each declared once: the menus, the Keyboard page,
//! Quick Actions, the tools' tooltips and the keys themselves read these (rivet_look::keys). The
//! ids are written in the settings file (`keys.tool_arrow=…`), so they never change.

use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const TAKE_SCREENSHOT: Action = Action::new("take_screenshot", "Take a Screenshot", "File", ""); // check-app: allow (its words are action-ID in locales)
pub const RECORD: Action = Action::new("record_screen", "Record the Screen…", "File", ""); // check-app: allow (its words are action-ID in locales)
pub const OPEN: Action = standard::OPEN.titled("Open…"); // check-app: allow (its words are action-ID in locales)
pub const COPY: Action = Action::new("copy", "Copy", "File", "Ctrl+C").browse(); // check-app: allow (its words are action-ID in locales)
pub const SAVE: Action = standard::SAVE;
pub const SAVE_AS: Action = standard::SAVE_AS.titled("Save As…"); // check-app: allow (its words are action-ID in locales)
pub const CLOSE_AFTER_COPYING: Action = Action::new("close_after_copying", "Close After Copying", "File", ""); // check-app: allow (its words are action-ID in locales)
pub const QUIT: Action = standard::QUIT.keys("Ctrl+Q, Ctrl+W");

pub const UNDO: Action = standard::UNDO;
pub const REDO: Action = standard::REDO;
pub const REMOVE_MARK: Action = Action::new("remove_mark", "Remove Mark", "Edit", "Delete, Backspace").browse(); // check-app: allow (its words are action-ID in locales)
pub const UNDO_CROP: Action = Action::new("undo_crop", "Undo Crop", "Edit", ""); // check-app: allow (its words are action-ID in locales)
pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");

pub const ZOOM_FIT: Action = Action::new("zoom_fit", "Zoom to Fit", "View", "Ctrl+0"); // check-app: allow (its words are action-ID in locales)
pub const ACTUAL_SIZE: Action = Action::new("actual_size", "Actual Size", "View", "Ctrl+1"); // check-app: allow (its words are action-ID in locales)
pub const MENU_BAR: Action = standard::MENU_BAR.group("View");

pub const TOOL_SELECT: Action = Action::new("tool_select", "Select", "Tools", "V").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_CROP: Action = Action::new("tool_crop", "Crop", "Tools", "C").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_ARROW: Action = Action::new("tool_arrow", "Arrow", "Tools", "A").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_LINE: Action = Action::new("tool_line", "Line", "Tools", "L").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_BOX: Action = Action::new("tool_box", "Box", "Tools", "R").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_OVAL: Action = Action::new("tool_oval", "Oval", "Tools", "O").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_PEN: Action = Action::new("tool_pen", "Pen", "Tools", "P").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_HIGHLIGHTER: Action = Action::new("tool_highlighter", "Highlighter", "Tools", "H").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_TEXT: Action = Action::new("tool_text", "Text", "Tools", "T").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_NUMBER: Action = Action::new("tool_number", "Number", "Tools", "N").browse(); // check-app: allow (its words are action-ID in locales)
pub const TOOL_BLUR: Action = Action::new("tool_blur", "Blur", "Tools", "B").browse(); // check-app: allow (its words are action-ID in locales)

pub const QUICK_ACTIONS: Action = standard::QUICK_ACTIONS.group("Help");
pub const KEYBOARD_SHORTCUTS: Action = standard::KEYBOARD_SHORTCUTS.group("Help");
pub const ABOUT: Action = Action::new("about", "About Rivet Snip", "Help", ""); // check-app: allow (its words are action-ID in locales)

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[
    TAKE_SCREENSHOT,
    RECORD,
    OPEN,
    COPY,
    SAVE,
    SAVE_AS,
    CLOSE_AFTER_COPYING,
    QUIT,
    UNDO,
    REDO,
    REMOVE_MARK,
    UNDO_CROP,
    PREFERENCES,
    ZOOM_FIT,
    ACTUAL_SIZE,
    MENU_BAR,
    TOOL_SELECT,
    TOOL_CROP,
    TOOL_ARROW,
    TOOL_LINE,
    TOOL_BOX,
    TOOL_OVAL,
    TOOL_PEN,
    TOOL_HIGHLIGHTER,
    TOOL_TEXT,
    TOOL_NUMBER,
    TOOL_BLUR,
    QUICK_ACTIONS,
    KEYBOARD_SHORTCUTS,
    ABOUT,
];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[
    Fixed { group: "File", label: "Paste a picture", keys: "Ctrl+V" },
    Fixed { group: "Edit", label: "Clear the selection, or stop a crop", keys: "Esc" },
    Fixed { group: "Tools", label: "Keep a line straight, or a shape square", keys: "Shift+drag" },
    Fixed { group: "Tools", label: "Finish the text / start a new line in it", keys: "Enter / Shift+Enter" },
    Fixed { group: "View", label: "Zoom", keys: "Ctrl+scroll" },
    Fixed { group: "View", label: "Move around a zoomed picture", keys: "Scroll, or middle-drag" },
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
    fn ctrl_y_redoes_and_a_tool_letter_waits_for_no_text_field() {
        let map = Keymap::new(ALL);
        assert_eq!(map.text(&REDO), "Ctrl+Shift+Z, Ctrl+Y");
        assert_eq!(map.text(&QUIT), "Ctrl+Q, Ctrl+W");
        assert_eq!(TOOL_ARROW.scope, rivet_look::keys::Scope::Browse);
    }
}
