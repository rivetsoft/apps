# The app menu

Rivet Shell's **App Menu** item puts the focused window's menus (File, Edit, View…) on the panel,
as on a Mac, after a Rivet menu that is always there. Rivet apps notice the item and hide their own
menu bars; when the item is gone (another desktop, no shell, the item taken off the panel, the
shell quit), they show their menu bars again, at once and without a restart.

Every piece keeps working alone. An app with no shell draws its menu bar as before. The shell with
no Rivet apps shows the Rivet menu and the focused app's name, and the menus of other apps that
use the same standard.

## Transport: standards only

Two questions need an answer: what an app's menus are, and which window they belong to.

| Standard | What it carries | What it needs | niri | Hyprland | Sway | Softcore | KWin |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `com.canonical.dbusmenu` | The menus themselves: a tree of items with labels, shortcuts, checks, enabled state; clicks go back to the app | Nothing from the compositor; the session bus | yes | yes | yes | yes | yes |
| `com.canonical.AppMenu.Registrar` | "This window's menu is at bus name X, path Y" (`RegisterWindow(u windowId, o path)`) | A program that owns the name (the menu's viewer); the window id is an X11 id | yes | yes | yes | yes | Plasma's |
| `org_kde_kwin_appmenu` (Wayland) | "This wl_surface's menu is at X, Y" | The compositor serves the protocol and tells the panel (through `org_kde_plasma_window`) | no | no | no | not yet | yes |
| `org.gtk.Menus` / `org.gtk.Actions` | GTK's menu model and actions | On Wayland the bus path reaches the panel only through `gtk_shell1` (Mutter); on X11 through window properties | no | no | no | no | no |

The choice:

- **Menus: `com.canonical.dbusmenu`.** Every global menu reads it (Plasma, Unity, the
  appmenu-gtk-module bridge, Qt's own `QDBusMenuBar`). Rivet Shell already reads it for tray
  icons' menus (`tray.rs`), and Rivet Manager already serves it for its tray icon.
- **Linking: `com.canonical.AppMenu.Registrar`, matched by process.** It is the one link that
  works on every layer-shell compositor today, because it needs nothing from the compositor. Rivet
  Shell owns the name and keeps each registration with the process id of the connection that made
  it (`org.freedesktop.DBus.GetConnectionUnixProcessID`). The compositors say which process owns
  the focused window (niri and Softcore `focused-window`, Hyprland `activewindow`, Sway's tree),
  so the shell matches the two. A Wayland window has no X11 id, so Rivet apps register window 0;
  the id is kept only to tell one process's registrations apart.
- **`org_kde_kwin_appmenu` is the follow-up.** It ties a menu to a surface rather than a process,
  which matters for programs with several windows. Softcore is ours, so it can serve the protocol
  and report each window's menu in `softcore msg -j windows` (`appmenu_service`,
  `appmenu_path`). Rivet Shell would then prefer that over the process match on Softcore. Named
  as a Softcore follow-up; not in this change.
- **GTK's own menu model is left out.** No compositor Rivet Shell runs on carries it on Wayland.

## How an app learns the item is there

**The well-known name `com.canonical.AppMenu.Registrar`, owned by Rivet Shell exactly while an
App Menu item is on one of its panels.** The shell takes the name when a panel gets the item and
releases it when the last one goes; the bus drops it if the shell quits or crashes.

Why this name rather than one of our own: it is the standard's own signal. Qt already hides a
`QMenuBar` and exports it when the Registrar appears, and Plasma's `kded` appmenu module only
takes the name while a global menu is shown (`org.kde.kappmenuview`) so that apps keep their
bars otherwise. Rivet Shell follows the same rule, so Rivet apps and other apps agree on when the
in-window bars go away. A private name such as `org.rivetsoft.Shell.AppMenu` would be a second
signal for the same fact.

A Rivet app (`rivet-menu`'s `AppMenu`) watches `NameOwnerChanged` for the Registrar. When
an owner appears, it serves its menus at `/MenuBar`, calls `RegisterWindow(0, /MenuBar)` and
hides its bar; when the owner goes, it shows its bar again. A failed registration keeps the bar.

## Matching the focused window to its menu

The status thread already asks the compositor for the focused window's title; it now asks for its
process id and app id too (one answer, the same call). The app menu thread keeps the
registrations: sender's unique name, window id, path, and the sender's process id.

1. A registration whose process is the focused window's process. When one process has several,
   the newest wins (a process with several windows shows the last registered window's menus
   until the Softcore protocol comes).
2. Else a registration whose process is a parent of the focused window's process (a launcher
   script that registered and then started the real program).
3. Else none: the item shows the app's name alone.

On compositors that don't give a process id (mango, others), the match falls back to the app id
against the registering process's program name. A Flatpak app's registration comes from its own
sandboxed process, whose id the bus reports as seen from the host, so the match holds.

The shell follows `LayoutUpdated` and `ItemsPropertiesUpdated` from the matched app and reads
the menus again; before showing a menu it calls `AboutToShow`, as dbusmenu asks.

## What the item looks like

From the start of the panel: the Rivet menu's icon, the app's name in bold, then its menus in
order. Each is a button the height of the panel, highlighted while its menu is open.

- **Menus** drop down under the panel in the shell's popup style (the tray menu's rows, joined to
  the panel when popups are set to attach), with shortcuts on the right, checks and radio dots,
  separators, disabled rows dimmed. A submenu opens in place, with a Back row, as the tray's
  menus do (a layer-shell popup is one surface).
- **Menu bar behavior.** With one menu open, moving the pointer over another menu's button opens
  that one instead; a second click on the open one closes it.
- **Overflow.** The item has a widest size (its options, 160 to 1200 points, 640 by default),
  and a panel short of room squeezes it further. Menus that don't fit go into a `»` button at
  the end, whose menu lists them as submenus. The app's name is cut short with an ellipsis
  before any menu is moved.
- **The app's name** is the Name of its launcher entry (the .desktop file matching its app ID).
  An app with no entry, such as one run from source and never installed, shows its program name
  (`rivet-contacts`). That's expected: installing it, or `--install-desktop-entry` from an
  installed copy, gives it its name.
- **Side panels** have no room for a row of words, so there the item is the Rivet icon alone,
  and its menu lists the app's menus as submenus under the Rivet entries.
- **Keyboard.** `rivet-shell msg app-menu` opens the first menu (the Rivet menu) with the
  keyboard in it: Up and Down move, Right opens a submenu or the next menu, Left goes back or to
  the menu before, Enter chooses, Escape closes. Compositors bind it to a key such as Super+F10.
  Alt alone isn't used: a layer-shell panel never sees a key pressed in a window.
  Inside a Rivet app with the item present, F10 asks the shell to open it through dbusmenu's own
  `ItemActivationRequested` signal, so no binding is needed there; Rivet Terminal leaves F10 to
  the programs running in it.
- **No menus.** When the focused app exports none, or nothing has the focus, the item shows the
  Rivet menu and the app's name alone (nothing but the Rivet menu when no window has the focus).
- **Per screen.** A panel shows the app's name and menus only while its screen's workspace in
  view holds the focused window. On an empty workspace, on another screen, or once the window
  closes or moves away, the panel shows the Rivet menu alone, with no name in its place. The
  window's workspace comes from the compositor (niri's and Softcore's `workspace_id`,
  Hyprland's `workspace.id`); where it isn't given (Sway, mango), the screen with the focused
  workspace shows the app, and where the compositor has no workspaces, every panel does while a
  window has the focus.

### The Rivet menu

Always first, always there, with Rivet's rivet icon (a drawn rivet, never the mascot). The icon is
a setting on the item: the rivet (default), the system's logo (`LOGO` in os-release, through the
icon theme), or an icon name or picture of one's own, as the launcher item's symbol works.

| Entry | Does | Shown when |
| --- | --- | --- |
| About This Computer | A small shell popup: the system's logo and name, the computer's name, processor, memory, the desktop and compositor, kernel and how long it has been on | always |
| Settings… | `rivet-shell settings` | always |
| Rivet Manager… | Opens Rivet Manager | `rivet-manager` (or `rivet-welcome`) is installed |
| Force Quit *App* | Stops the focused app at once (SIGKILL to its process) | a window has the focus and its process is known |
| Lock | The power menu's Lock | always |
| Suspend | The power menu's Suspend | `systemctl` is there |
| Log Out… / Restart… / Shut Down… | The power menu asking to confirm, as its own buttons do (or at once, with confirming turned off) | Restart and Shut Down: `systemctl` is there |

The power entries are named as the power menu names them (Suspend, not Sleep), and the ones
hidden from the power menu in Settings are hidden here too. "Rivet Welcome" is Rivet Manager's
old name; the entry uses today's name. An entry whose program is missing is left out.

About This Computer is a shell popup rather than rivetfetch in a terminal: it needs no other
program, and a terminal window opened for a summary would stay behind when it's read.

## Other apps

| Apps | Where | Today |
| --- | --- | --- |
| Rivet apps | everywhere Rivet Shell runs | menus on the panel, bars hidden |
| Qt 5/6 apps using Qt's generic theme (qt5ct/qt6ct, Rivet's own Qt setup) | any compositor | `QDBusMenuBar` registers with the Registrar when it appears; the shell matches by process. Works for one window per process; apps that create their bar before the shell starts keep it until restarted |
| KDE apps (plasma-integration theme) on Wayland | KWin only | they tie menus through `org_kde_kwin_appmenu`, which only KWin serves; left out until Softcore serves it |
| GTK 3 apps | X11 / Xwayland with appmenu-gtk-module | registered through the Registrar with an X11 window id; matched by process like the rest |
| GTK 3/4 apps on Wayland | none of these compositors | left out |
| Electron, Firefox, Chromium | none | no dbusmenu export on Wayland; left out |

Left out means quietly: those apps keep their own bars, and the item shows their name.

## What a Rivet app leaves out

With the menus on a panel, a Rivet app leaves out its menu bar and the menu (hamburger) button
that stands in for a hidden bar, so the menus are in one place. The window's Show Menu Bar
toggle isn't on the panel: it would hide nothing there. Keyboard shortcuts work as before.

## Rivet apps: one menu description

Each app describes its menus once, in the same immediate-mode style egui menus are written in:

```rust
fn menus(&mut self, m: &mut rivet_menu::Menus) {
    m.menu("File", |m| {
        if m.item("New Window", "Shift+Ctrl+N", true) { self.new_window(); }
        m.separator();
        if m.check("Show Hidden Files", "Ctrl+H", self.s.hidden) { self.toggle_hidden(); }
    });
}
```

`Menus` either draws an egui menu bar (the in-window bar, unchanged in look) or records a tree
for dbusmenu. A click from the panel is played back: the next frame runs `menus` again in record
mode with that item marked, so the very same `if m.item(…)` runs the action, on the UI thread, as a
click in the window does. Ids are given in order; a click also carries the label it was shown with,
and fires only when both still match, so a menu that changed in between never runs the wrong item.

The crate is `crates/rivet-menu` (egui, zbus and `rivet-look` for the hamburger's button).

## Bar, hamburger and right-click: one style, one function

Every app draws all of its menus from that one `menus` function and in one style, `menu_style`
(at least `MENU_WIDTH` 220 wide, rows padded 10 by 5, 3 apart). No app sets a menu's width or
padding of its own.

| Where | Call | When |
| --- | --- | --- |
| In-window bar | `egui::MenuBar::new().ui(ui, \|ui\| self.menus(&mut Menus::draw(ui)))` | `Placement::Bar` |
| Hamburger | `rivet_menu::hamburger(ui, "Menu", \|m\| self.menus(m))`, in the toolbar | `Placement::Hamburger` |
| Panel | `appmenu.frame(ctx, \|m\| self.menus(m))`, every frame | `Placement::Panel` |
| Right-click | `rivet_menu::context(&resp, \|m\| { … })` | Any right-click menu |
| Any other popup | `Menus::popup(ui)` inside it | A button's own menu |

The hamburger draws each top-level menu (File, Edit, View) as a submenu, so it holds the same
rows as the bar. A right-click menu is written with the same `item`, `check`, `radio`,
`separator`, `note` and `menu` (a submenu) as the bar; it is never exported to the panel.

```rust
rivet_menu::context(&resp, |m| {
    if m.item("Rename", "F2", true) { self.rename(&file); }
    m.menu("Open With", |m| { /* … */ });
});
```

**Where the menus go.** `appmenu.placement(show_bar)` gives `Placement::Bar`, `Hamburger` or
`Panel`: while a panel shows the menus, neither the bar nor the hamburger is drawn (see What a
Rivet app leaves out). Otherwise the menu bar setting decides.

**The menu bar setting.** Every app with menus reads one key, `rivet_menu::bar::KEY`
(`show_menubar`), from its settings file, through `rivet_menu::bar::shown(value, program)`.
When the key isn't set, the bar is on only in Files (`rivet-files`), Edit, Notes, FTP and
Mail (`bar::ON_BY_DEFAULT`); every other app opens with its hamburger. A person turns the bar on or
off with `bar::SHORTCUT` (Ctrl+M) or the Menu Bar check the app writes in its View menu
(`if !m.recording() && m.check("Menu Bar", bar::SHORTCUT, self.show_bar)`), in any app, so the
hamburger always holds the way back to the bar:

```rust
match self.appmenu.placement(self.show_bar) {
    Placement::Bar => { egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui))); }
    Placement::Hamburger => { rivet_menu::hamburger(ui, "Menu", |m| self.menus(m)); }
    Placement::Panel => {}
}
```

`Menus::draw_styled` is kept only while Files and FTP still pass a style of their own; it goes
once they draw with `Menus::draw`.

## Pieces

- `crates/rivet-menu`: `Menus` (draw or record), `menu_style`, `context`, `hamburger`,
  `Placement`, `bar`, the dbusmenu server, the Registrar watch, `AppMenu` (what an app holds).
- `apps/rivet-shell/src/appmenu.rs`: the Registrar, the registrations and the dbusmenu reader;
  `appmenu_ui.rs`: the item and its popups; `about.rs`: About This Computer.
- Apps on it: Files, Edit, Notes, Terminal, FTP and Mail (the six with a menu bar), and every
  other app that writes its menus in `rivet_menu`.

## Follow-ups

- Softcore: serve `org_kde_kwin_appmenu` and report each window's menu in `softcore msg`; bind F10
  to `rivet-shell msg app-menu` in its default keys.
- Rivet apps with a hamburger or toolbar menu and no menu bar (Calendar, Mail, Cinema…) move to
  `rivet_menu::hamburger` and `AppMenu` in the standardization's wave 2, so their menus show on
  the panel too.
