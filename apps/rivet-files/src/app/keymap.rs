//! The keyboard map (F1): every shortcut, on Preferences' Keyboard page, a card per group.
//! Vim keys get their own card at the top while they're switched on.
//!
//! Key specs: `|` separates alternatives (shown as "or"), `/` pairs (shown as "/"),
//! `+` joins keys pressed together, and a space keys pressed one after another (`g g`).

use eframe::egui;

type Group = (&'static str, &'static [(&'static str, &'static str)]);

const NAVIGATION: Group = ("Getting around", &[
    ("Up/Down/Left/Right", "Move between items"),
    ("Shift+Up/Shift+Down", "Extend the selection"),
    ("Home/End", "First / last item"),
    ("Enter", "Open"),
    ("Alt+Left/Alt+Right", "Back / forward"),
    ("Alt+Up|Backspace", "Parent folder"),
    ("Alt+Home", "Home folder"),
    ("Ctrl+L", "Type a location"),
    ("Tab", "Complete the suggested folder"),
    ("Ctrl+P", "Quick Open: go to any folder"),
]);

const FILES: Group = ("Files", &[
    ("Ctrl+C/Ctrl+X/Ctrl+V", "Copy / cut / paste"),
    ("Ctrl+Z/Ctrl+Shift+Z", "Undo / redo"),
    ("F2", "Rename (Bulk Rename with several)"),
    ("Delete", "Move to Trash"),
    ("Shift+Delete", "Delete permanently"),
    ("Ctrl+N", "New folder"),
    ("Ctrl+Shift+N", "New window"),
    ("Ctrl+A", "Select all"),
    ("Esc", "Clear the selection"),
    ("Ctrl+I|Alt+Enter", "Properties"),
    ("Ctrl+D", "Bookmark this folder"),
    ("Space", "Preview (Left / Right step, Enter opens)"),
]);

const FIND: Group = ("Search and filter", &[
    ("Ctrl+F", "Filter this folder (or start typing)"),
    ("Enter", "Search subfolders too"),
    ("Ctrl+Shift+F", "Filters"),
    ("Ctrl+Shift+P", "Quick Actions: every command"),
]);

const VIEW: Group = ("View", &[
    ("Ctrl+1/Ctrl+2/Ctrl+3", "Icon / list / compact view"),
    ("Ctrl+Plus/Ctrl+Minus", "Zoom in / out"),
    ("Ctrl+H", "Hidden files"),
    ("F5|Ctrl+R", "Reload"),
]);

const WINDOW: Group = ("Panels and modes", &[
    ("F3", "Split view"),
    ("F6", "The other pane (split view)"),
    ("F7", "Terminal mode"),
    ("F8", "Status bar"),
    ("F9", "Sidebar"),
    ("F11", "Peek"),
    ("F12", "Zen mode"),
    ("Ctrl+M|F10", "Menu bar"),
]);

const APP: Group = ("Tabs and window", &[
    ("Ctrl+T/Ctrl+W", "New tab / close tab"),
    ("Ctrl+Tab/Ctrl+Shift+Tab", "Next / previous tab"),
    ("Ctrl+Comma", "Preferences"),
    ("F1", "This map"),
    ("Ctrl+Q", "Close the window"),
]);

const VIM: Group = ("Vim keys", &[
    ("j/k", "Move down / up"),
    ("h/l", "Left / right (in the list: parent / open)"),
    ("Minus/o", "Parent folder / open"),
    ("g g/G", "First / last item"),
    ("5 j/1 0 G", "Counts: move 5, go to item 10"),
    ("V", "Visual: select as you move (Esc ends)"),
    ("y y", "Copy"),
    ("d d|x", "Cut"),
    ("p", "Paste"),
    ("c w", "Rename"),
    ("D", "Move to Trash"),
    ("Dot|z h", "Hidden files"),
    ("H/L", "Back / forward"),
    ("Slash", "Search this folder"),
    ("Colon", "Quick Actions"),
    ("Tilde", "Home"),
]);

/// How a key name reads ("Plus" is "+").
fn cap_text(k: &str) -> &str {
    match k {
        "Plus" => "+",
        "Minus" => "−",
        "Comma" => ",",
        "Slash" => "/",
        "Colon" => ":",
        "Tilde" => "~",
        "Dot" => ".",
        other => other,
    }
}

/// A whole spec as it reads on the Keyboard page: "Ctrl+C", "Ctrl+Plus or Ctrl+Minus" as
/// "Ctrl++ or Ctrl+−", "g g".
fn spec_text(spec: &str) -> String {
    spec.split('|')
        .map(|alt| alt.split('/').map(|pair| pair.split('+').map(|chord| chord.split(' ').filter(|k| !k.is_empty()).map(cap_text).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("+")).collect::<Vec<_>>().join(" / "))
        .collect::<Vec<_>>()
        .join(" or ")
}

/// Preferences' Keyboard page: every shortcut, a card per group, with the Vim keys first
/// while they're on.
pub(super) fn keyboard_page(ui: &mut egui::Ui, vim: bool) {
    let groups = [VIM, NAVIGATION, FILES, FIND, VIEW, WINDOW, APP];
    for g in groups.iter().filter(|g| vim || g.0 != VIM.0) {
        let rows: Vec<(String, String)> = g.1.iter().map(|(k, what)| (what.to_string(), spec_text(k))).collect();
        let rows: Vec<(&str, &str)> = rows.iter().map(|(w, k)| (w.as_str(), k.as_str())).collect();
        rivet_look::prefs::card(ui, g.0, |ui| rivet_look::prefs::keys(ui, &format!("files-keys-{}", g.0), &rows));
    }
}

#[cfg(test)]
mod tests {
    use super::spec_text;

    #[test]
    fn specs_read_as_keys() {
        assert_eq!(spec_text("Ctrl+C"), "Ctrl+C");
        assert_eq!(spec_text("Ctrl+Plus|Ctrl+Minus"), "Ctrl++ or Ctrl+−");
        assert_eq!(spec_text("g g"), "g g");
        assert_eq!(spec_text("Alt+Left/Alt+Right"), "Alt+Left / Alt+Right");
    }
}
