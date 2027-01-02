# Keyboard shortcuts

Every Rivet app reads its keys from one keymap, so a key does the same thing in every app, the
menus, the Keyboard page and Quick Actions all show the same keys, and anyone can change any of
them. Each app's Preferences has a Keyboard page: click a row and press the new keys, and Reset
or Reset All puts them back. The changes are kept in the app's settings file as `keys.ID=` lines.

The code is `rivet_look::keys`; the standard actions are in `rivet_menu::standard`. This page is
the standard keymap, the exceptions, and how an app declares its keys.

## The rules

1. Follow GNOME and KDE where they agree, VS Code inside Edit, and each kind of app's own
   convention: YouTube's J, K and L in Cinema, Gmail's letters in Mail, Ctrl+Shift in Terminal.
2. Apps never use Super, which is the compositor's. Alt+F4, Ctrl+Alt+F1 to F12, Ctrl+Alt+Delete
   and Print are left alone too.
3. A plain letter or digit works only while no text field has the keyboard (a `browse()`
   action). Keys with Ctrl or Alt, and the F-keys, work anywhere in the window.
4. Terminal adds Shift to every Ctrl key and leaves the F-keys and Alt and a digit to the programs
   running in it.
5. Ctrl and a digit belong to an app's views (view modes, sections, zoom presets, headings). Alt
   and a digit go to tab N.
6. Each key is written once, in the app's `src/keys.rs`, and shown everywhere from there.

Matching is the same in every app: the modifiers must be exactly the ones written (Ctrl+N
doesn't fire with Shift held), the letter typed counts before the key's place on the keyboard
(so AZERTY and QWERTZ get the letters on their keys), digits count by their place, and with
Shift held a symbol key counts as what the layout types on it without Shift: German's + key is
Ctrl+Shift++, Russian's . key is Ctrl+Shift+. (Shift makes it a comma). A key whose
symbol isn't Latin counts as the Latin one another layout in the keymap puts there, else by its
place. The layout comes from the compositor (keys/layout.rs in rivet-look); away from Wayland,
symbols count by what was typed, then by place.

Rivet Edit's terminal panel is the one place inside another app where programs run. While it has
the keyboard, Edit keeps only Ctrl+Shift chords, its terminal keys (Ctrl+`, copy and paste), next
and previous tab (they go between terminals), Preferences and zoom; every other key goes to the
program.

## The standard keymap

| Action | Key | Exceptions |
| --- | --- | --- |
| Quick Open | Ctrl+P | Reader: Ctrl+P prints |
| Quick Actions | Ctrl+Shift+P | |
| Preferences | Ctrl+, | |
| Keyboard Shortcuts (the Keyboard page) | F1, Ctrl+? | Terminal: Ctrl+Shift+? |
| Menu Bar | Ctrl+M | Terminal: Ctrl+Shift+M |
| Open the menus | F10 (on the panel while Rivet Shell's App Menu is there) | |
| Right-click menu from the keyboard | Shift+F10, Menu | |
| Find | Ctrl+F | Terminal: Ctrl+Shift+F. Files: Ctrl+F filters the folder |
| Find Next / Find Previous | F3 / Shift+F3, and Enter / Shift+Enter in the find field | |
| Replace | Ctrl+H | Files, FTP: Ctrl+H shows hidden files |
| New Tab | Ctrl+T | Terminal: Ctrl+Shift+T |
| Close Tab | Ctrl+W | Terminal: Ctrl+Shift+W closes the pane, then the tab |
| Reopen Closed Tab | Ctrl+Shift+T | |
| Next Tab / Previous Tab | Ctrl+PgDn / Ctrl+PgUp, and Ctrl+Tab / Ctrl+Shift+Tab | Terminal: also Ctrl+Shift+Right / Left |
| Move Tab Right / Left | Ctrl+Shift+PgDn / Ctrl+Shift+PgUp | Terminal: also Ctrl+Shift+. / , |
| Go to tab 1 to 9 | Alt+1 to Alt+9 | |
| New Pane | Ctrl+Shift+Enter | |
| Next Pane / Previous Pane | F6 / Shift+F6 | Terminal: Ctrl+Shift+] / [ |
| Close Pane | Ctrl+Shift+W | |
| Sidebar | F9 | |
| Peek (the preview pane) | F11 | |
| Full Screen | F11 | Files, Notes: F11 is Peek. Terminal: Ctrl+Shift+F11. Cinema, Long Shot: F too |
| Zen Mode | F12 | Edit: F12 goes to a definition |
| Zoom In / Zoom Out / Usual Size | Ctrl+= (Ctrl++) / Ctrl+- / Ctrl+0 | Terminal: Ctrl+Shift+= (Ctrl+Shift++) / - / Backspace |
| Reload | F5 | Long Shot: F5 is the slideshow. Mail: F5 checks for mail |
| New (the app's main thing) | Ctrl+N | Files, FTP: Ctrl+N is New Window |
| New Window / New Folder | Ctrl+Shift+N | Files, FTP: New Window is Ctrl+N, New Folder Ctrl+Shift+N |
| Open / Open Folder | Ctrl+O / Ctrl+Shift+O | Edit: Ctrl+O opens a folder |
| Save / Save As / Save All | Ctrl+S / Ctrl+Shift+S / Ctrl+Alt+S | |
| Undo / Redo | Ctrl+Z / Ctrl+Shift+Z, Ctrl+Y | |
| Select All | Ctrl+A | Terminal: Ctrl+Shift+A |
| Rename | F2 | |
| Move to Trash / Delete Permanently | Delete / Shift+Delete | |
| Properties | Alt+Enter, and Ctrl+I where it's free | Notes: Ctrl+I is italic |
| Back / Forward / Open Parent | Alt+Left / Alt+Right / Alt+Up | Files: Backspace goes back too. FTP, Vice: Backspace goes up. Notes: Ctrl+[ / Ctrl+] |
| Close Window | Ctrl+W where there are no tabs | Files, Notes: Ctrl+Q. Terminal: Ctrl+Shift+Q |
| Quit | Ctrl+Q | Terminal: none. Recap, Manager: quits the tray too |

## The exceptions, in each app's metadata

An app that moves a standard action off its standard key, or leaves it with none, lists the
action's id in `keys-exceptions` in its `[package.metadata.rivet]`, and the table above says why.
Adding keys beside the standard ones needs no exception.

| App | keys-exceptions |
| --- | --- |
| Files | `new_window` |
| FTP | `new_window` |
| Edit | `open_folder` |
| Notes | `back`, `forward` |
| Terminal | `new_tab`, `close_tab`, `quit`, `next_pane`, `previous_pane`, `select_all`, `find`, `zoom_in`, `zoom_out`, `zoom_reset`, `keyboard_shortcuts`, `menu_bar`, `full_screen` |

Softcore's own bindings are in its settings file (`softcore-settings`). It leaves Ctrl+Tab to the
apps: its own windows of one app switch with Alt+` (above Tab on a US keyboard) and Alt+Shift+`. Rivet
Shell's keys live in its own popups, and the compositor binds `rivet-shell msg`.

## Declaring an app's keys

Every app with a window has a `src/keys.rs` (`rivet-build new` writes one):

```rust
use rivet_look::keys::{Action, Fixed};
use rivet_menu::standard;

pub const NEW_ITEM: Action = Action::new("new_item", "New Item", "File", "Ctrl+N");
pub const NEXT: Action = Action::new("next_item", "Next Item", "Go", "Down, J").browse();
pub const PREFERENCES: Action = standard::PREFERENCES.group("Edit");
pub const QUIT: Action = standard::QUIT;

/// Every action, in the order the Keyboard page shows them.
pub const ALL: &[Action] = &[NEW_ITEM, NEXT, PREFERENCES, QUIT];

/// Keys the Keyboard page shows that can't change.
pub const FIXED: &[Fixed] = &[Fixed { group: "Go", label: "Close Preferences or a dialog", keys: "Esc" }];

#[cfg(test)]
mod tests {
    #[test]
    fn every_key_does_one_thing() {
        assert_eq!(rivet_look::keys::check(super::ALL), Vec::<String>::new());
    }
}
```

- An `Action` has an id (written in the settings file, so it never changes), its words (Title
  Case, as the menus show it; `.titled()` changes a standard one's), its group (the menu it's in
  and its card on the Keyboard page) and its keys. `.browse()` makes it work only while no text
  field has the keyboard, `.text()` only inside the app's own editor.
- The app keeps a `Keymap` in its settings: `Keymap::load(keys::ALL, &file)` and `store`.
- Each frame, `keymap.take(ctx, |scope| …)` returns the ids of the actions pressed, and a
  `BINDINGS: &[(Action, Cmd)]` table turns them into the app's commands.
- Menus use `m.action(&keymap, &A, enabled)` and `m.action_check(…)`; tooltips read the key with
  `keymap.shown(&A)`.
- Preferences' Keyboard page is `rivet_look::keys::page(ui, id, &mut keymap, keys::FIXED)`; save
  the settings when it returns true.
- Quick Actions is `rivet_look::keys::quick_actions` for an app with no list of its own.
- Screenshot runs can set keys with `RIVET_KEYS_SET="id=Ctrl+J;id2="`, show a row listening with
  `RIVET_KEYS_LISTEN=id`, and show a clash with `RIVET_KEYS_TAKEN=id=Ctrl+T`.

## What rivet-build check holds an app to

`rivet-build check APP` (and `check-app.py all` in CI) fails an app with a window on:

- `keys`: no `src/keys.rs`, or no test running `keys::check(ALL)`, which fails when two actions
  share a default key where both can be pressed.
- `keys-standard`: a standard action moved off its standard key, or left with none, without its
  id in `keys-exceptions`.

Rivet Shell, Softcore and Rivet Greeter have no keymap of their own and aren't checked.
