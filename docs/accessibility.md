# Accessibility

Every Rivet app has to work with a screen reader and with the keyboard alone. egui hands its
widgets to AccessKit, which reaches AT-SPI on Linux, so Orca can read a Rivet window the way it
reads a GTK one. That only works when the apps say what their controls are, and most of Rivet's
controls are drawn by hand. This page is the rule each of them follows, and what is shared.

## Where Rivet stands

An audit of December 2026: what Rivet Shell, Softcore and the apps already do for each need,
and what's missing. The first round of work takes the gaps in the order they're listed under
each heading; the on-screen keyboard waits for a later round.

| Need | Rivet Shell | Softcore | The apps |
| --- | --- | --- | --- |
| Screen reader | Every layer surface has its own AccessKit adapter (`access_surface`); Settings uses eframe's. | Draws its own title bars, tabs, switcher and overview, which no screen reader sees. | AccessKit on in every app with a window; the shared controls are named and checked (`rivet-kit/tests/access.rs`). Hand-drawn controls are named app by app, unevenly. |
| High contrast | Follows the desktop's wish through `rivet-look`. No switch of its own. | Tells GTK, Qt and Firefox through its portal, but only when the GTK theme's name says high contrast. Glass turns solid. | `theme::apply` draws every edge and strengthens text, in every style; backgrounds and the accent stay as they were. |
| Text size | Its own Small, Medium, Large for the shell only. | Title bars follow the look. | Each app follows the desktop font's size (GTK settings or gsettings) or its own Text size. Nothing makes every app bigger at once. |
| Reduce motion | Its pop-ups and slides stop when the desktop asks. | Stops sliding when `gtk-enable-animations` is off; its own Animations switch turns everything off. Its portal doesn't say `reduced-motion`. | egui's animations, smooth scrolling and Rivet's own slides stop when the desktop asks. |
| Cursor size | Appearance, Cursor: a size slider. | `cursor_size`, and `XCURSOR_SIZE` for what it starts. | Follow the compositor. |
| Keyboard | Launcher, pop-ups and Settings work from the keyboard. Panels and the dock can't be reached without a pointer. | Every window action has a key; default keys are listed in its manual. | Tab, arrows, Enter, Esc and Shift+F10 everywhere, with a focus ring (below). |
| Sticky, slow and bounce keys | None. | None: xkbcommon doesn't do them, so the compositor has to. | Follow the compositor. |
| Magnifier | None. | None. | Some apps zoom their own content (Reader, Long Shot, Terminal); nothing zooms the screen. |
| On-screen keyboard | None of its own. | Takes `zwp_virtual_keyboard_v1` and input methods, so wvkbd or squeekboard work. | Follow the compositor. |

### Gaps, and the first round

- **Screen reader.** Run the apps under a real AT-SPI bus and fix what reads as "unknown" or
  nameless, starting with Rivet Files, Rivet Shell's Settings and Rivet Manager. Later: the
  rest of the apps, Softcore's own surfaces (switcher, overview, title bar tabs), and a check
  per app like `rivet-kit/tests/access.rs`.
- **Magnifier.** A Softcore zoom that follows the pointer and the focused window, on
  Softcore's own keys (Super+Alt+8, Super+Alt+=, Super+Alt+-, as in GNOME), so it works
  without the shell, and `rivet-shell msg zoom` for scripts, which drives Softcore's zoom or
  Hyprland's.
- **High contrast and text size.** One switch and one text scale for the whole desktop, in
  Rivet Shell's Settings, kept in the look file every app already watches so they change live,
  and told to other apps through Softcore's portal. High contrast also makes backgrounds plain
  and the accent readable on them.
- **Reduce motion.** One switch in the same place that `rivet-look`, Rivet Shell and Softcore's
  springs, slides and window effects all follow, also told through the portal.
- **Sticky, slow and bounce keys.** In Softcore's keyboard handling, with their settings in
  Softcore's settings and in the same Settings page.
- **Later.** Reaching panels and the dock from the keyboard (a key that moves focus to the
  panel), Softcore's own surfaces in the accessibility tree, and an on-screen keyboard of
  Rivet's own. Until then, wvkbd or squeekboard work under Softcore.

## Turned on everywhere

Each app builds eframe with the `accesskit` feature (the apps turn eframe's default features
off, so it has to be named). AccessKit costs nothing until a screen reader or another assistive
tool asks for the tree: egui only builds it while one is listening.

`rivet_look::a11y` holds what the apps share:

- **`Access`**, a trait on `egui::Response` that names a control drawn by hand and gives it a
  role and a state: `.role(Role::Tab, name)`, `.selected(on)`, `.toggled(on)`,
  `.expanded(open)`, `.described(text)`, `.tip(text)` for a tooltip that is also the name
  of an icon button, and `.announce()` for words that change while a person waits (a status
  note, "Copied"), which a screen reader then says without moving the keyboard.
- **`area(role, name)`**, a `UiBuilder` that names a region (a tab strip, a sidebar, a list).
- **The focus ring.** `a11y::setup`, which `LiveLook::frame` calls, adds an egui plugin that
  draws a ring in the accent around whatever has the keyboard, from the first Tab until the next
  click. `a11y::ring_inside` puts it inside the edge of a large area (Rivet Files' file list).
- **Right-click menus from the keyboard.** The same plugin turns Shift+F10 into a right-click
  on whatever has the keyboard, so every `context_menu` opens from the keyboard with no work in
  the app, and puts the keyboard on the menu's first item, so a screen reader says the menu.
  A list that is one Tab stop says which row's menu to open with `a11y::menu_at`.
- **The desktop's wishes.** `a11y::high_contrast()` and `a11y::reduced_motion()` follow the
  desktop portal's Settings (`org.freedesktop.appearance` `contrast` and `reduced-motion`, which
  Softcore and GNOME serve, and GNOME's `enable-animations` and `high-contrast`), else the GTK
  settings files (`gtk-enable-animations`, a high-contrast `gtk-theme-name`). A thread listens
  for changes and redraws. `theme::apply` takes them up: with high contrast every edge is drawn
  and secondary text is close to the main text; with reduced motion egui's animations and smooth
  scrolling stop, and Rivet's own slides (tabs moving into place) end at once. A program with
  its own animation checks `reduced_motion()` too.
  `RIVET_HIGH_CONTRAST=1` and `RIVET_REDUCED_MOTION=1` set them for a screenshot.
- **Rivet's own switches.** Rivet Shell's Settings has an Accessibility page that writes
  `contrast=high`, `motion=reduced` and `text=PERCENT` (100 to 200) to the look file every app
  already watches (`~/.config/rivet/look`), read through `a11y::desktop()`. `high_contrast()`
  and `reduced_motion()` are on when either the desktop or these ask; `a11y::text_scale()`
  multiplies each app's own text size (`LiveLook` and Rivet Files apply it through
  `fonts::scale`, so text drawn with `ui_font` or scaled by `fonts::scale()` follows; give
  `RichText::size` a size times `fonts::scale()`, never a bare number). Softcore serves `contrast` and `reduced-motion` from them through
  its portal, and with reduced motion its layout stops sliding and springing. Firefox and GTK
  read GNOME's `enable-animations` rather than the portal, so Softcore's portal turns it off
  while Reduce motion is on and back on after, unless the person changed it in between or had
  it off already (it keeps `~/.local/state/softcore/enable-animations-off` while it's the one
  that turned it off).
  `RIVET_TEXT_SCALE=150` sets the text size for a screenshot.

- **Names from the row.** The same plugin fills in what a control left out, after each frame's
  tree is built: a list, slider or field with a label to its left on its line (the "label,
  control" rows of `prefs::grid`) is labelled by that label, and something that takes a click,
  has a name and no role is a button. Naming it yourself is still better.
- **What egui leaves out.** The plugin also calls the window by its title (egui leaves it
  nameless and Orca says "frame"), makes the buttons, check boxes and radio buttons in a menu
  menu items (and a menu whose entries sit side by side a menu bar), and reads a panel's edge
  as a whole percent from 0 to 100 rather than egui's fraction. egui calls every panel edge
  "Resize panel": name it with `a11y::name_panel_edge(ui, salt, name)` after the panel.
- **Choices picked from the keyboard.** Orca says a radio button's change only when it saw the
  Space itself, which it can't under most Wayland compositors, so `widgets::segmented` says the
  choice picked from the keyboard ("150%, selected") itself.
- **Pictures, not controls.** `a11y::picture_only(ui)` hides what a `Ui` holds from a screen
  reader, as a picture is: Rivet Shell's Settings draws its previews with the real widgets, and
  without it they read as a second panel of buttons.

## The rule for a new control

egui's own widgets (`Button`, `Checkbox`, `TextEdit`, `Slider`, menus) name themselves from
their text. Anything else that takes a click or the keyboard follows these four steps:

1. **A role.** Say what it is with the AccessKit role a person would expect: `Button`, `Tab`,
   `CheckBox` or `Switch`, `ListBoxOption` (a row in a list you pick from), `TreeItem`,
   `MenuItem`, `Slider`. A control left without one reads as "unknown".
2. **A name.** What a person would call it, in the words on screen: the file's name, the tab's
   label, "Close". An icon button takes its tooltip as its name (`.tip("Close")`). A text field
   or slider without a visible label next to it gets `.accessible_name(…)`; with one, use
   `.labelled_by(label.id)`.
3. **Its state.** `.selected` for the chosen row, tab or place, `.toggled` for anything on or
   off, `.expanded` for something that opens and closes. Set it every frame from the same value
   the drawing uses, so the two can't disagree.
4. **The keyboard.** It's reachable with Tab, or it's part of something that is: a list is one
   Tab stop whose arrows move through its rows, and then the row under the keyboard is the
   list's active descendant (`set_active_descendant`), so a screen reader reads each row
   reached. Enter or Space activates what has focus; egui does this for any control with
   `Sense::click()`. Esc closes what's on top. Shift+F10 opens its right-click menu.

A control only for the pointer (a drag handle, the empty space behind a toolbar that opens a
menu) shouldn't be a Tab stop: use `Sense::CLICK` or `Sense::DRAG` without `FOCUSABLE`, and
still give it a role and a name, because a screen reader lists it all the same. Make sure what
it does can be done another way: the toolbar menu from the app's menu, a pane's size from the
keyboard.

## Checks

- `rivet_kit::access::tree` runs a few frames with AccessKit on and gives the tree;
  `access::unlabeled` lists every node a person can click or Tab to that has no name or reads
  as "unknown", with where it is on the window. `crates/rivet-kit/tests/access.rs` draws the
  shared controls and fails on any such node: add a new shared control to it.
- `RIVET_SHOT_ACCESS=out.txt` with any app's `--screenshot` writes the tree of that screen and
  the nameless controls in it beside the picture, so a page that only a check can open (a
  Settings page, a Manager view) can be read too.
- In a live session, make the apps build the tree (`gdbus call --session --dest org.a11y.Bus
  --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status
  IsEnabled '<true>'`, or start Orca), then read it with a pyatspi script or Accerciser.

## Rivet Shell's surfaces

Rivet Shell's panels, dock, launcher, pop-ups and notifications are layer-shell surfaces drawn
without winit, so eframe's AccessKit adapter never sees them. Each surface gets an adapter of
its own instead (`rivet_look::access_surface`, started from `apps/rivet-shell/src/access.rs`):
it costs nothing until a screen reader asks, and what the screen reader asks for (a click, focus)
comes back as egui input. The lock screen and the login screen use the same adapter, one per
screen. The Settings window is an ordinary window and uses eframe's.

## What AccessKit doesn't carry yet

AccessKit 0.25's AT-SPI side has no expanded or collapsed state, so Orca can't say whether a
folding section is open even though Rivet sets it; the state is in the tree for when it does.
