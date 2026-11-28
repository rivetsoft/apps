# Qt apps

Rivet's apps are egui, but a desktop runs Qt apps too: Ladybird, Qt Designer, KeePassXC and
the rest. This page is for contributors: how Rivet gives Qt apps the desktop's colors, the
rules that keep it from touching a Plasma setup, where it stops working, and what we found
when we tested it with Ladybird.

## How it works

Qt has no color files of its own to follow, so Rivet goes through qt6ct and qt5ct, the Qt
settings tools. Each plugs into every Qt app as a platform theme, named by
`QT_QPA_PLATFORMTHEME`, and reads a color scheme from its folder under `~/.config`.

- **The scheme.** [`rivet-look::qt`](../crates/rivet-look/src/qt.rs) turns a Rivet palette
  into a qt5ct/qt6ct color scheme (Qt's color roles in Qt's order, for active, inactive and
  disabled windows; Qt 5 reads the first 21, Qt 6 all 22 including Accent) and writes it as
  `rivet-colors.conf` in the folder of each tool that's installed. A file is only written
  when its contents change, by renaming a finished one into place.
- **Where the palette comes from.** Rivet Shell writes the scheme from the palette it shows:
  matugen's colors when it follows the desktop, otherwise its own theme. matugen is not
  needed. See `apply_qt` in [`themed.rs`](../apps/rivet-shell/src/themed.rs).
- **The switch.** Rivet Shell's Settings, Applications, Qt apps, on by default
  (`qt_colors` in the shell's settings). Without qt6ct installed, nothing is written and the
  card says to install it. Turning it off removes Rivet's scheme, and a tool still pointed at
  it falls back to its own colors.
- **The platform theme.** While Rivet's scheme is in use (a tool is installed, the scheme is
  there and the tool's settings pick it), `rivet_look::qt::session_theme()` answers `qt5ct`.
  One value covers both Qt versions: Qt 5 apps load qt5ct, and qt6ct registers itself under
  `qt5ct` as well as its own name, so Qt 6 apps load qt6ct. Rivet Shell sets it for the apps
  it launches (through `rivet-xdg`'s launch environment) and for the ones D-Bus and systemd
  start (`dbus-update-activation-environment`); Softcore sets it for the apps it spawns.

### Staying out of Plasma's way

The rules, all in `rivet-look::qt` and the Shell code that calls it:

- Rivet only writes its own scheme files. `qt6ct.conf` (or `qt5ct.conf`) is created only
  when there is none yet. When one exists and picks other colors, the card offers a "Use These
  Colors" button, which sets the two keys that choose a scheme and keeps every other line.
- Nothing is set under KDE Plasma (`XDG_CURRENT_DESKTOP` contains `KDE`), whose own
  platform theme already colors Qt apps from Plasma's settings.
- Nothing is set when the session already names a platform theme. The person's choice, or
  Softcore's, stays, and the card says which theme is in charge.

### Why not kdeglobals

The other route is Plasma's: write `~/.config/kdeglobals` and run Qt apps with the KDE
platform theme. We rejected it. The KDE platform theme comes from plasma-integration, which
on Fedora pulls in 278 packages and 296 MiB; qt6ct is 0.8 MB. And kdeglobals is Plasma's own
file, which Rivet must never write on a machine that also runs Plasma. The KDE route's one
advantage is Flatpak (below), and getting it would also need a global Flatpak override.

### Flatpak

No Flatpak runtime ships qt6ct, so Flatpak Qt apps don't get Rivet's palette. They don't
break either: a platform theme the app can't load falls back silently to Qt's portal theme,
so they still follow dark and light and the accent through the settings portal. Ladybird's
Flatpak followed both live.

### What's live and what needs a restart

- **Open Qt apps restyle live.** qt6ct reloads its folder about 3 seconds after a file in it
  changes. Qt Designer went from a dark palette to a light one within about 9 seconds of a
  wallpaper change.
- **Apps started before the scheme existed** need a restart: they were started without
  `QT_QPA_PLATFORMTHEME`, and a running process can't be given a new one.
- **Turning the switch off** removes the scheme, but apps already started keep the variable
  (and so qt6ct's own colors) until they start again. D-Bus can't take a variable away, so
  the activation environment gets an empty value until the next sign-in.

## Tested with Ladybird

Ladybird is the Qt app we checked most closely, because it has two surfaces: its own chrome
(Qt) and web pages, which follow the desktop through `prefers-color-scheme`.

**What was tested.** Ladybird 2026.48.0, both the Fedora RPM (Qt 6.11) and the Flatpak
(`org.ladybird.Ladybird`, KDE runtime 6.10), on Fedora 45, in a headless Softcore session
(`XDG_CURRENT_DESKTOP=softcore`) with the real xdg-desktop-portal and Softcore's Settings
portal backend.

**What follows the portal.**

- Web pages follow the portal's dark or light live, within about a second, in every
  configuration we tried: `QT_QPA_PLATFORMTHEME` set to qt6ct, set to `xdgdesktopportal`,
  unset, and with qt6ct set dark while the portal said light.
- The chrome's accent (the address field's focus ring and text selection) follows the
  portal's `accent-color` live, native and Flatpak. Selected rows, such as the address
  field's suggestions, keep Ladybird's own blue unless a Ladybird color theme is picked.
- Ladybird's tabs, toolbar and menus are its own design, so beyond the accent the Qt palette
  only reaches their light or dark.

**Chrome without a Qt platform theme.** With `QT_QPA_PLATFORMTHEME` unset on a desktop
that is neither GNOME nor KDE (Softcore, niri and the like), Qt loads its "generic" platform
theme, which reads nothing from the portal. Qt then reports no color scheme and its light
default palette, and Ladybird decides its chrome's dark or light from Qt alone. Pages come up
dark, from the portal, inside light chrome. Rivet's qt6ct setup fixes this as a side effect,
which is one more reason a Rivet session should always name a platform theme. The fix on
Ladybird's side would be small: Ladybird already keeps what the portal said for its pages, so
the chrome could prefer that answer when its theme follows the system, and restyle when the
portal's value changes. The trade-off is that someone with a dark Qt palette and a light
portal would get light chrome, matching their pages, where today they get dark chrome around
light pages.

**Half a restyle on dark to light.** With qt6ct and a scheme that changes with the desktop,
switching an open window from dark to light leaves it half done: the tab strip and address
field go light, but the toolbar's background stays dark until the window is closed. New
windows are right. The portal's `color-scheme` change arrives about 3 seconds before qt6ct
reloads its palette, so the likely cause is that the toolbar's style is rebuilt on the color
scheme change but not on the palette change that follows.

**AccentColor and AccentColorText ignore the desktop.** In web content, the CSS system
colors stay fixed whatever the portal or Qt says: `AccentColor` is rgb(61, 174, 233),
`AccentColorText` is black, and `Highlight` is that blue at 50%, in light and dark, in
both builds. Checkboxes and range inputs use the same blue. Other browsers map
`AccentColor` to the system accent. This isn't a small change on the Qt side: the accent
would have to travel to the page renderer the way the color scheme does.

**Issue #14750** (pages not following the desktop's dark mode) was closed by its reporter on
November 21, 2026, and we couldn't reproduce it on 2026.48.0.

None of this has been reported to Ladybird.

### How to test it

Two things make these checks quick and repeatable:

- **A probe page.** A local page that every 400 ms posts
  `matchMedia('(prefers-color-scheme: dark)').matches` and the computed values of
  `AccentColor`, `AccentColorText`, `Canvas` and `Highlight` (from elements styled with
  them) to a small local server. The log then shows exactly when a page saw a change, with no
  screenshots needed. A `<div style="background: AccentColor; color: AccentColorText">` on
  a desktop whose accent isn't blue shows the accent problem at a glance.
- **A live portal switch.** Change the portal's `org.freedesktop.appearance`
  `color-scheme` (and `accent-color`) while the browser is open, through the desktop's
  settings, or by changing Rivet Shell's theme under Softcore. Then compare the probe's log
  with screenshots of the chrome taken before and some seconds after, since qt6ct's reload
  comes about 3 seconds after the portal's signal.

Under Softcore, start test apps with `softcore msg action spawn` so they stay running
between commands; a process started from a shell that exits is sent SIGHUP.
