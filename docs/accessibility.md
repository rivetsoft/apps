# Accessibility

Every Rivet app has to work with a screen reader and with the keyboard alone. egui hands its
widgets to AccessKit, which reaches AT-SPI on Linux, so Orca can read a Rivet window the way it
reads a GTK one. That only works when the apps say what their controls are, and most of Rivet's
controls are drawn by hand. This page is the rule each of them follows, and what is shared.

## Where Rivet stands

An audit of December 2026: what Rivet Shell, Softcore and the apps already do for each need,
and what's missing. The first round of work takes the gaps in the order they're listed under
each heading; the on-screen keyboard came in the round after (below).

| Need | Rivet Shell | Softcore | The apps |
| --- | --- | --- | --- |
| Screen reader | Every layer surface has its own AccessKit adapter (`access_surface`); Settings uses eframe's. | Draws its own title bars, tabs, switcher and overview, which no screen reader sees. | AccessKit on in every app with a window; the shared controls are named and checked (`rivet-kit/tests/access.rs`). Each app's own controls on its main screens and Preferences are named and checked (`access-check`), and read through a real AT-SPI bus (`atspi-e2e`). |
| High contrast | Follows the desktop's wish through `rivet-look`. No switch of its own. | Tells GTK, Qt and Firefox through its portal, but only when the GTK theme's name says high contrast. Glass turns solid. | `theme::apply` draws every edge and strengthens text, in every style; backgrounds and the accent stay as they were. |
| Text size | Its own Small, Medium, Large for the shell only. | Title bars follow the look. | Each app follows the desktop font's size (GTK settings or gsettings) or its own Text size. Nothing makes every app bigger at once. |
| Reduce motion | Its pop-ups and slides stop when the desktop asks. | Stops sliding when `gtk-enable-animations` is off; its own Animations switch turns everything off. Its portal doesn't say `reduced-motion`. | egui's animations, smooth scrolling and Rivet's own slides stop when the desktop asks. |
| Cursor size | Appearance, Cursor: a size slider. | `cursor_size`, and `XCURSOR_SIZE` for what it starts. | Follow the compositor. |
| Keyboard | Launcher, pop-ups and Settings work from the keyboard. Panels and the dock can't be reached without a pointer. | Every window action has a key; default keys are listed in its manual. | Tab, arrows, Enter, Esc and Shift+F10 everywhere, with a focus ring (below). |
| Sticky, slow and bounce keys | None. | None: xkbcommon doesn't do them, so the compositor has to. | Follow the compositor. |
| Magnifier | None. | None. | Some apps zoom their own content (Reader, Long Shot, Terminal); nothing zooms the screen. |
| On-screen keyboard | Its own (below), turned on from the Accessibility page. | Takes `zwp_virtual_keyboard_v1` and input methods, so Rivet Shell's keyboard, wvkbd or squeekboard work. Mod+Alt+K shows and hides the shell's. | Follow the compositor. |

### Gaps, and the first round

- **Screen reader.** Done for the apps: every app's main screens and Preferences have a check
  per app (`access-check`), and Calc, Files, Manager, Notes and Edit read through a real
  AT-SPI bus, with Orca (`atspi-e2e`). Still to do: dialogs and pages the checks
  don't open; the links inside formatted text (a message, an event's notes), which read as the
  text around them and can't be reached one by one; and Softcore's own surfaces (switcher,
  overview, title bar tabs).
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
  panel) and Softcore's own surfaces in the accessibility tree.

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
- `rivet-dev access-check [APP…]` draws every app's main screens and its Preferences with
  their sample data (the scenes are listed in `utilities/lib/access-check.py`) and fails on a
  nameless control in any of them; CI runs it. `--show` lists what each scene has, `-v` the
  whole tree with where each node is. A new screen worth checking gets a scene there.
- `rivet-dev atspi-e2e [APP…]` reads apps through a real AT-SPI bus, the way Orca does: a
  headless Softcore on a private D-Bus session with its own AT-SPI bus, told a screen reader is
  listening, so no window opens on any screen and nothing of the running desktop is touched.
  `utilities/lib/atspi-read.py` then checks through libatspi that the app is on the bus, its
  window is called by its title, no control a person can reach is nameless or "unknown", and a
  button pressed through AT-SPI reaches the app. It needs at-spi2-core, dbus and PyGObject with
  Atspi's typelib (not pyatspi), and Softcore's libraries, so CI doesn't run it yet.
  `ORCA=orca` runs Orca 51 in the same session, its speech written to its debug log, and
  prints what it says as the keyboard moves through the first few buttons. Calc, Files,
  Manager, Notes and Edit pass, with Orca saying "Menu button", "Show history (F9) button",
  "Open the parent folder button", "Go to a file… button, Ctrl+P" and so on.
- In a live session, make the apps build the tree (`gdbus call --session --dest org.a11y.Bus
  --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status
  IsEnabled '<true>'`, or start Orca), then read it with a pyatspi script or Accerciser.

### What it costs

AccessKit waits on the bus until something asks, and egui builds no tree until then. Measured
in December 2026 on release builds in a headless Softcore, three runs each: the AT-SPI bus
saying nobody listens, then a reader walking every node (`atspi-read.py`), PSS five seconds
after the window is up:

| Program | Window up, nobody listening | With a reader | PSS, nobody listening | With the whole tree read |
| --- | ---: | ---: | ---: | ---: |
| Rivet Calc | 122 ms | 122 ms | 67.7 MB | 67.6 MB |
| Rivet Files | 123 ms | 125 ms | 76.8 MB | 77.6 MB |
| Rivet Shell (panel, dock, wallpaper) | | | 37.0 MB | 38.0 MB |

Nobody listening costs nothing measurable, and a screen reader adds under a megabyte, the
tree and the bus connection, in Files and in the shell's three surfaces. There is nothing to
make lazier.

## Rivet Shell's surfaces

Rivet Shell's panels, dock, launcher, pop-ups and notifications are layer-shell surfaces drawn
without winit, so eframe's AccessKit adapter never sees them. Each surface gets an adapter of
its own instead (`rivet_look::access_surface`, started from `apps/rivet-shell/src/access.rs`):
it costs nothing until a screen reader asks, and what the screen reader asks for (a click, focus)
comes back as egui input. The lock screen and the login screen use the same adapter, one per
screen. The Settings window is an ordinary window and uses eframe's.

A plugin's own popup (Shell plugin API 2, such as the Start Menu) is drawn by the shell from
the nodes the plugin gives, so it gets this for free: each app is a list option named by the
app, buttons and power buttons are named by their label or action, a `choice` is tabs, and the
popup is named by its `title`. The keyboard goes everywhere a pointer does: typing goes to the
search, arrows move through what can be chosen, Tab goes from one part to the next, Enter opens,
Ctrl and an arrow move a pinned app, the Menu key or Shift+F10 opens an app's right-click menu,
and Esc closes a menu, empties the search or goes back before it closes the popup.

## The on-screen keyboard

Rivet Shell has an on-screen keyboard of its own (`apps/rivet-shell/src/osk.rs`), turned on
from Settings, Accessibility. It is one more of the shell's layer surfaces and not a program
beside it: the shell already has the surfaces drawn in software in the four styles, an
AccessKit adapter per surface, the settings file and its page, `rivet-shell msg` and the
panel's items, and a second program would have needed a copy of each.

- **Typing.** Through `zwp_virtual_keyboard_v1`, as real key presses: the key goes down when
  the pointer does and comes up when it lets go, so a held key repeats the way a held key on a
  keyboard does (the app or the compositor repeats it). Shift, Ctrl, Alt, Super and AltGr are
  sent as their own keys around the key they hold for, never as a modifier state, so Caps
  Lock, Num Lock and the layout in use stay the compositor's, and its shortcuts (Super+Q)
  work from the on-screen keyboard too. The surface never takes the keyboard, so what it
  types goes to whatever window has it, the shell's own launcher included.
- **The layout.** The keys are read from the keymap the compositor hands every client
  (`wl_keyboard.keymap`), with xkbcommon: each key shows what the person's layout types with
  it, plain, with Shift, with AltGr and with both, and a dead key shows its accent. So it
  follows any xkb layout, not a list of them; us, de, fr and es are held to by tests. The same
  keymap is the virtual keyboard's, so a key's number means the same to the compositor.
  A layout with a third level gets an AltGr key, and one that needs the key beside the left
  Shift (de, fr, es) gets it. Where no keymap came, the layout `XKB_DEFAULT_LAYOUT` names is
  used. With several layouts in one keymap, it shows the one in use as of the last time the
  compositor told the shell, which is when one of the shell's own pop-ups had the keyboard.
- **Sticky keys.** One click on Shift, Ctrl, Alt, Super or AltGr holds it for the next key; a
  second keeps it until a third lets go (a line under the word marks a kept one). Caps is the
  layout's own Caps Lock key.
- **The symbols page.** `?123` swaps the letters for the function keys, the signs (each typed
  with the key and level the layout has it on; a sign the layout can't type is left out), and
  Home, End, Page Up, Page Down, Insert and Delete. The arrows are on both pages.
- **When it shows.** From the Keyboard panel item, `rivet-shell msg osk` (`show`, `hide`;
  `osk type TEXT` types a text through it, for scripts and checks) and a key: Softcore binds
  Mod+Alt+K, and any other compositor can bind the command. With "Show when a text field is
  ready for typing" on, the shell is also the seat's input method (`zwp_input_method_v2`),
  only to hear a text field take the keyboard through `text-input-v3` (GTK, Qt, and Rivet's
  own apps through winit): the keyboard comes up, and goes when the field lets go, unless it
  was brought up by hand. It commits no text that way. A seat has one input method, so where
  fcitx5 or IBus runs, the compositor says no and the keyboard comes up by hand.
- **Place and size.** Docked along the bottom with room made for it (an exclusive zone, so
  windows move clear), or floating: a card dragged by the dots along its top, kept where it
  was left. Five sizes, from 70% to 140%, from the keyboard's own − and + or from Settings.
- **Dwell.** With "Type by resting the pointer on a key" on, a rest of half a second to two
  seconds types the key, for people who point but can't press. A line along the key's foot
  fills as the wait runs out, and resting on in the same spot doesn't type twice.
- **Styles.** Drawn in the desktop's style: Modern's filled round keys, Retro's square
  outlined ones that turn to the text's color when held, Glass's wells the desktop shows
  through, and Aged Beige's raised buttons that press in.
- **Names.** Every key is a button named for what it types now (so "A" with Shift held), the
  sticky keys and Caps are switches that say whether they hold, and the controls along the top
  are named by their tooltips. A screen reader's click presses a key once.
- **Pictures and checks.** `RIVET_SHELL_OSK=1` (or a list of `float`, `symbols`, `shift`,
  `ctrl`, `caps`) with `--screenshot` draws it, in `RIVET_SHELL_OSK_LAYOUT`'s layout.
- **Touch.** The keyboard takes fingers themselves (`wl_touch`), each on a key of its own: a
  key goes down as its finger lands, and a second finger landing before the first has lifted
  types the first key and then its own, so two thumbs type in the order they land. A held
  key repeats under a finger as under the pointer, and the sticky keys and `?123` turn as
  the finger lands. Dwell is the pointer's and doesn't count a resting finger.
- **Not yet.** Word suggestions. Typing a character the layout doesn't have. Sliding from
  one key to the next without lifting.

## Touchscreens and pens

Touch works across the desktop, with no setting to turn on.

- **Rivet Shell's own surfaces** (the panels, the dock, the launcher, quick settings and the
  other pop-ups, notifications, the power dialog, the Start Menu and the on-screen keyboard)
  take `wl_touch` (`crates/rivet-look/src/touch.rs`, `Fingers`). A tap is a click. A long press, eight
  tenths of a second, opens what a right click opens. A drag scrolls a list. A notification
  swiped to the side goes off the screen, and one in the list is removed; the list's Clear
  buttons, which otherwise show under the pointer, are there to tap once a finger has been
  used. A finger on a panel or the dock that hides counts as the pointer being there. The
  hot corner is the pointer's; Softcore's edge swipes are the finger's way to the overview.
  The lock screen and the login screen (`rivet-lockscreen`) take `wl_touch` the same way: a
  tap on the password, a power button or the player is a click, and the first finger down
  puts the face on its display. Rivet Shell's on-screen keyboard can't show on the lock
  screen (nothing of the session is drawn while the screens are locked), so typing the
  password still takes a keyboard.
- **Softcore** gives each touch to the app under it, or clicks for an app that doesn't take
  touch, keeps three fingers for the strip, the workspaces and the overview, and a swipe
  in from the top or bottom edge for the overview and the launcher. A pen gets pressure,
  tilt, its buttons and its eraser through tablet-v2, and the app with the keyboard gets the
  tablet's pad: its buttons, rings and strips, in their groups and modes. Its manual's "Touch and pens" has
  the settings, and which display a touchscreen or a tablet lies over.
- **Rivet's apps** get fingers from winit through eframe: a tap, a long press for the
  right-click menu, a drag to scroll, and two fingers to zoom where an app zooms. The
  shared widgets that counted on a hovering pointer don't with a finger
  (`crates/rivet-look/src/touch.rs`): a tab's × closes it only once the tab is open and the
  × shows, and the gaps between panes are wide enough to take hold of. egui lets a list be
  dragged only once it knows of a touchscreen, and judges what a press takes hold of by the
  frame before; so a window's very first touch gets a frame of its own and the pointer it
  presses follows in the next (`FirstTouch`), and that first drag scrolls like the rest.
- **Not yet.** Text selection handles. Swiping the lock screen away. An on-screen keyboard on
  the lock screen. Hover-only hints (tooltips) have no finger equivalent. A pad's buttons do
  nothing of Softcore's own (no bindings), and its dials (tablet-v2's version 2) aren't passed
  on.

## What AccessKit doesn't carry yet

AccessKit 0.25's AT-SPI side has no expanded or collapsed state, so Orca can't say whether a
folding section is open even though Rivet sets it; the state is in the tree for when it does.
