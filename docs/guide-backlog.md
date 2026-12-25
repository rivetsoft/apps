# User guide backlog

What the user docs will be written from. When a description in an app is cut down to one
sentence, the full explanation goes here, under the app and the page, with the place it came from.
Once the docs exist, each entry becomes a page or section, and the app gets a "Learn more" link to
it.

## Rivet Shell

### Settings: hints cut to one line (standardization, wave 2)

From Rivet Shell's Settings, where each hint is now one short sentence.

- **Clipboard** (`settings_app.rs`): passwords copied from a password manager are never kept in
  the history. Turning the history off forgets every copy, pinned ones too.
- **Notifications** (`settings_app.rs`): past notifications stay in quick settings. If mako, dunst
  or another shell is running, that program shows notifications instead of Rivet Shell.
- **Colors, contrast** (`settings_app/colors.rs`): 0 keeps the generated scheme as designed.
- **Displays** (`settings_app/displays.rs`): the shell adds one line to the end of the compositor's
  config file so the screen settings made here take effect, and saves a copy of the original first.
  After you apply, the screens go back to how they were unless you keep the changes in time.
- **Idle and lock** (`settings_app/idle_lock.rs`): the lock command has to stay open until you
  unlock, so the shell knows the screen is locked. With swaylock, leave out `-f`.
- **AI item** (`settings_app/item_opts.rs`): Claude, Codex and Grok use the sign-in from their own
  apps. For OpenRouter or DeepSeek, add the key to the shell's AI environment file as
  `OPENROUTER_API_KEY` or `DEEPSEEK_API_KEY`.
- **Sub panels** (`settings_app/panel_editor.rs`): moving the pointer straight through the edge
  doesn't open the panel; it has to pause there.
- **Side panels** (`settings_app/panel_editor.rs`): numbers sit under their symbols, the clock wraps
  onto lines and the window title runs downward. Plugins you turn on appear under Add Item.
- **Plugins** (`settings_app/plugins.rs`): third-party plugins are made by other people.
- **Softcore, blur** (`settings_app/softcore_page.rs`): Rivet Shell blurs behind its own surfaces in
  their own shapes; turn that on in Appearance.
- **Softcore, key bindings** (`settings_app/softcore_page.rs`): a binding with no action takes one
  of Softcore's own away.
- **Applications** (`settings_app/themed_apps.rs`): kitty, Ghostty, Alacritty, foot, Zed and btop
  can take the theme's colors. Qt apps opened before the theme was turned on take it when they
  start again.
- **Weather** (`settings_app/weather_opts.rs`): the weather is asked for only while the widget or
  the panel item is on.
- **Window look** (`settings_app/window_look.rs`): gaps, borders and corners can be set in Rivet
  Shell's Settings on niri, Hyprland and mango; on other compositors, in the compositor's own
  settings.

### Import / Export: backing up the setup and using it on another computer

A saved setup holds the panels and their items, the dock, widgets, the launcher, the look (style,
accent, light or dark, fonts), the wallpaper itself and which plugins are on. Screens and their
scale, the network, idle and power times, and any command (hooks, the lock command, the picture
editor) stay with each computer. Export… writes it to one file and Import… opens one; with Burrow
Bubble paired, Save to Burrow Bubble keeps it on your server and the list there pulls one down.
Opening a setup shows what it changes, part by part; Apply keeps the setup it replaces, and Undo
puts that back. The full list is in docs/shell-profiles.md.

### Plugins: hooks

From `settings_app/plugins.rs`, Hooks section.

A hook is a command that runs when something happens in the shell. The command receives
`RIVET_EVENT` (the event's name) and, for some events, more details as `RIVET_` variables:

| Event | Details |
| --- | --- |
| An idle step was reached | `RIVET_STAGE`: dim, lock, screen-off, suspend |
| Someone came back after idle | `RIVET_STAGE` |
| The wallpaper changed | `RIVET_PATH` |
| The style switched between dark and light | `RIVET_MODE`: dark, light |
| A notification arrived | `RIVET_APP`, `RIVET_SUMMARY`, `RIVET_BODY`, `RIVET_URGENCY` |
| Do Not Disturb turned on or off | `RIVET_ON`: true, false |
| The active workspace changed | `RIVET_KEY`, `RIVET_NAME` |
| What's playing changed | `RIVET_TITLE`, `RIVET_ARTIST`, `RIVET_PLAYER`, `RIVET_PLAYING` |

### Plugins: writing your own

From `settings_app/plugins.rs`, the removed "Write a plugin" section. `apps/rivet-shell/PLUGINS.md`
is the full reference.

A plugin is a folder with a `plugin.conf` (name, exec, mode, interval, events) and a program in
any language. The program prints what its panel item shows (plain text, or JSON with text, an
icon, a menu and launcher entries), and it hears about clicks and the hook events. It can also add
settings and a launcher command (`@name`). Disk Space comes with the shell as an example to copy,
and the official ones (Notes, FTP and the rest) are in Get Plugins.

### Plugins: getting more

From `settings_app/plugins.rs`, the Get Plugins window ("Other people make third-party plugins. A
plugin can do anything you can, so turn on only ones you trust.").

The list is `shell/registry.json` in rivetsoft/plugins. Every release of a plugin is pinned in it
(its version, archive, the archive's checksum and the oldest shell it runs on), and listings and
every update are reviewed and approved by Rivetsoft before people get them; the shell installs the
newest release it runs on and refuses a download that doesn't match its checksum. A release that
turns out to be harmful is revoked in `shell/revoked.json`: the shell turns it off and keeps it off,
and its row in Settings, Plugins says why. A plugin can still do anything you can, which is why
third-party plugins carry the warning. Installing copies the plugin into
`~/.local/share/rivet-shell/plugins/`; it runs only once it's turned on. Remove deletes that folder
and keeps the plugin's settings. View Source opens the plugin's own page. A plugin that isn't in
the list can be installed from a terminal (`rivet-shell plugin install FILE`), with no checksum
to check it against. `apps/rivet-shell/PLUGINS.md` has how to share one.

### Panels: zones

From `settings_app/panel_editor.rs`.

A panel has three zones. On a top or bottom panel, Left starts at the panel's left end, Center sits
in the middle and Right ends at the right end. On a side panel the zones are Top, Middle and Bottom.
On a side panel, numbers sit under their symbols, the clock wraps onto lines and the window title
runs downward. When items don't fit, the ones nearest the middle are hidden first.
The Center zone is in the middle of the panel whenever Left and Right fit beside it, so on a
full-length panel it is in the middle of the screen however uneven the sides are. When a side is too
long to fit, the center moves toward the other side to make room; only when nothing fits are both
sides cut.

### Panels: islands

From `settings_app/panel_editor.rs`, Shape: Islands (and the hint under it).

With Shape set to Islands, the panel draws no bar of its own. Each group, and each run of items
that aren't in a group, floats as its own pill (an island) with the panel's look: its corners,
opacity, outline and shadow. Islands are 8 points apart. With "Groups that touch fuse into one
shape" on, groups side by side make one island. A group's background fills its island.

The space between islands isn't part of the panel: clicks there reach the windows under it, and
the pointer can rest there without the panel taking it. Windows still keep one row's room from the
edge, as with a floating panel. Islands use the panel's distance from the edge and room before
windows, so a Large group can grow into that room.

Sub panels can't be islands; they stay drawers or bars.

### Panels: clear and Fit

From `settings_app/panel_editor.rs` (Length, Fit), `settings_app/look_opts.rs` (Opacity, Popups) and `bar.rs` (`halo`).

A panel's Opacity, on its own page, goes from 0% to 100%; Appearance, the dock and notifications
stop at 30%. Under 30% each item on the panel gets a soft shadow, dark under light text and light
under dark text, so it reads on any wallpaper; the panel's own shadow and outline fade out with it,
and its popups float off it, solid, whatever Popups says. Items in a group with a background keep
that background instead of a shadow. With Blur on, a panel between 1% and 96% blurs what's behind it
where the compositor can; at 0% nothing is blurred.

Length goes down to 5% of the screen's width (or height). Fit makes the panel as long as its items
need, measured as it's drawn, so it grows and shrinks as they change (a longer window title, a new
tray icon). Fit panels share a row by the same rule as other panels.

### Panels: sharing a row

From `settings_app/panel_editor.rs` (Length, Placed and the line under them) and `panels.rs` (`rows`).

Panels on the same edge of a screen share a row when they fit side by side. Make each one shorter
than the screen with Length and choose where it sits with Placed (Left, Center or Right; Top,
Middle or Bottom on a side), for example three floating panels along the top: one on the left,
one in the middle and one on the right. Together they keep only as much room from windows as the
tallest of them, and the space between them belongs to the windows underneath, so clicks there
reach the windows. Each panel still hides on its own.

The rule for who shares, in the order of the panel tabs: a panel joins the row of the panel before
it on that edge when it doesn't overlap any panel already in that row. When it would overlap one,
it starts a new row, past the first, as panels always stacked before. So panels never cover each
other, and moving a panel left or right among the tabs (which changes the order) is how to put it
in a different row. A row of panels that all hide keeps no room and sits past the rows that do.
The line under Placed says which panels a panel shares its row with, or which one it overlaps.
The small screen on each panel's tab shows its row, with the other panels in it drawn faintly.

A sub panel stays with its own panel wherever that panel sits in the row: it rolls out from under
that panel, as long as it and in line with it. One set to its own length is placed from its
panel's start, middle or end, by its own Placed setting.

### Panels: sub panels

From `settings_app/panel_editor.rs` (Add Sub Panel, and a sub panel's own card), `panels.rs` and
`rivet-shell msg subpanel`.

A sub panel is a panel that stays rolled up under another panel, its host, until it's asked for.
It holds items like any panel (zones, groups, its own look and size) and takes its edge and
screen from its host. Add one with Add Sub Panel on a panel's page; it gets a button on that
panel, which can be moved or removed like any item, and added to other panels from Add Item.

Three ways to open one: its button; a key bound in the compositor to
`rivet-shell msg subpanel NAME` (add `open`, `close` or `stay` to do only that; with no name, the
first sub panel); and pausing the pointer for a moment just past the host (below a top panel, above a bottom one), which can be
turned off. The place to pause runs the length of the host's bar: from the last few points of the bar, on the
side the sub panel rolls out from, to a little past the host, where a small handle shows while
the sub panel is rolled up. Moving straight through on the way to or from the panel doesn't
open it. The handle has a section of its own under Look. It can be hidden; drawn as a bar, a
line, an arrow (pointing the way the sub panel rolls out) or dots; made 12 to 400 points long
and 2 to 10 thick; placed at either end of the panel or its middle; set from 8 points over the
panel's edge to 40 points away from it; shown in the panel's own color (outlined) or the
primary, secondary or tertiary color; and made see-through, down to 15%. The place that takes
the pointer grows to take in the handle wherever it's put.

"Rolls Back Up": it stays while the pointer is on it or one of its popups is open, and for the
time set (4 seconds to start with, 1 to 30) after the pointer leaves or after it was opened
without being visited. It draws over windows. Opening one closes the host's other sub panels
that roll up. "Stays Open": it's opened and closed only by its button or key, stays across
restarts, and keeps its room from windows the way its host does. Right-clicking the button
switches between the two; one switched back to rolling up waits its usual time first.

"Join it to the panel, like a drawer pulled out of it" (on to start with): the sub panel's bar
begins where its panel's bar ends, with no room between them, its corners on that side are
square, and it fills in under the panel's rounded corners, so the two read as one shape. Only
the sub panel right under the panel joins it; one stacked after another that's left open sits
below as a bar of its own. "Match the panel's length and place" (always so for a drawer) makes
the sub panel as long as its panel and in line with it, whatever its own length says.

"Attached to" moves a sub panel to another panel. When its host is removed the sub panel is
kept, attached to nothing and not shown, until it's given another. A sub panel under a panel
that hides brings that panel out with it. With several screens, a key opens the sub panel on
each screen it's on; its button, only on that screen.

### Panels: the App Menu item

`apps/rivet-shell/src/panels.rs`, "App Menu". The item shows a Rivet menu, then the focused
app's name and its menus, as on a Mac. Rivet apps (Files, Edit, Notes, Terminal, FTP, Mail) hide their
own menu bars and menu buttons while the item is on a panel, and show them again when it's taken
off or the shell quits. Other apps show their menus there when they share them the standard way
(Qt apps with Qt's own menus); the rest keep their own and the item shows their name. Menus that
don't fit go under », and the item's options set how wide it gets and the Rivet menu's symbol.
F10 in a Rivet app opens the menus on the panel; `rivet-shell msg app-menu` does it from a
compositor key binding. Design: docs/app-menu.md.

### Panels: groups

From `settings_app/panel_editor.rs`, the Groups card (help lines cut from the app):

- Grouped items share one background, and a group can fold extra items behind an arrow.
- Choose a group's chip to change it. The number beside each item in the list above shows its group; click it to move the item to another group, start a new one or take it out.
- Background and Text each have a color button: it shows the color chosen and opens the palette's colors, with a picker for any other. The palette's colors are a grid: the accents (primary, secondary, tertiary), their containers (quieter versions of them), the surface's levels from low to highest, then error and outline. Each one's name shows on pointing at it. A group painted in one keeps it when the wallpaper changes the palette: it's kept as the color's name, not its value. When the desktop's colors don't have one (no matugen, or the shell's own style), it's made from the accents and the panel's surface. The primary is the accent.
- Opacity: how solid the group's background is, from 10% to 100%; the text keeps reading on what shows through.
- Min width (Min height on a side panel): the group is at least this long, its items in the middle, and grows past it only when its items need more. Put the App Menu or Window Title in a group with a Min width wider than most apps' menus, and the Center zone stops moving as the focused app changes. The App Menu item's own Widest setting caps it from the other side.
- Spacers between groups: a spacer that isn't in a group is plain room. Groups fused into one shape end at it, each in its own rounded end, and as islands it's the room between two islands. A spacer inside a group is room inside the group's background.
- Size: Compact draws a group's items smaller, in a pill about 70% of the panel's thickness; Large draws them larger, in a pill that fills the bar (as islands, a little past it into the room around the panel). Either way the group stays on the same middle line as the other items. Items outside a group follow the panel. A group's own Height, when set, decides its pill's thickness instead.

### Weather: where it comes from, and what leaves the computer

(`weather.rs`, `settings_app/weather_opts.rs`: "Open-Meteo is asked for the weather at this place…")

The weather is one reading for one place, shown by the desktop widget (Widgets › "The weather for
a place you choose") and by the Weather panel item, whose popup has the next hours and the week.
Both share the place and the units, set under Widgets › Weather or from the item's gear.

Choosing a place: type a town's name and press Find, then pick from the places found. The name
goes to Open-Meteo's place search; the shell keeps the place's name, latitude and longitude in
its settings file. Nothing finds the computer's location by itself.

While the widget or the item is on and a place is chosen, the shell asks Open-Meteo for that
place's forecast every 15 minutes, and again after a minute when a try fails. With both off,
nothing is asked. It needs curl, and no account or key. The Refresh button in the popup reads
again at once. `rivet-shell msg weather` opens the popup from a key.

Readings are kept in metric and shown in the units chosen, so changing units is instant. The
units start as °F and mph where the computer's region uses them (United States, Liberia,
Myanmar), else °C and km/h.

For anyone adding a widget: `weather_ui` draws the weather from parts (`Part::Place`, `Now`,
`Details`, `Hours(n)`, `Days(n)`). `view` stacks the parts asked for into a rectangle,
`height` says how tall they are, and `icon` draws a sky at any size. The desktop card and the
popup are two choices of parts over the same reading (`Extra::weather`).

### Displays and window look: how Rivet Shell changes the compositor's settings

From `settings_app/displays.rs` and `settings_app/window_look.rs`.

Rivet Shell keeps its screen and window settings in a file of its own next to the compositor's
config (`rivet-shell.kdl` for niri, `rivet-shell.conf` or `rivet-shell.lua` for Hyprland,
`rivet-shell.conf` for mango). The compositor's config needs one include line at the end so these
settings take effect; Settings adds it on request and first saves the original as
`NAME.rivet-backup`. Niri needs version 25.11 or later. "Leave the Screens to …" removes the
screens from Rivet Shell's file so the compositor's own config sets them again.

### Applications: terminals and editors in the theme's colors

Location: `apps/rivet-shell/src/settings_app/themed_apps.rs`, Applications, "Terminals and
editors"; the work is `apps/rivet-shell/src/themed.rs`.

- kitty, Ghostty, Alacritty, foot, Zed and btop. Each one installed has a switch; the rest are
  left out.
- Turned on, Rivet writes one file of its own in that program's settings folder, in the
  program's own format, and writes it again whenever the theme's colors change. The colors
  are Rivet's: the windows' background and text, the accent, secondary and tertiary, and
  sixteen terminal colors made the way Rivet Terminal makes its own, so red stays reddish
  while leaning toward the theme. This works with a palette chosen in Rivet too, with or
  without matugen.
- Rivet never rewrites a program's settings file. What points the program at Rivet's file:
  - kitty: the line `include rivet-colors.conf` in `kitty.conf`. Add the Line adds it at the end.
  - Ghostty: the line `theme = rivet` in its `config`. Add the Line adds it at the end.
  - foot: the line `include=~/.config/foot/rivet-colors.ini` at the top of `foot.ini`, before
    the first section, which is the only place foot reads it. Add the Line puts it there.
  - Alacritty: `import = ["rivet-colors.toml"]` under `[general]` in `alacritty.toml`, added by
    hand, because where it goes depends on what the file already has.
  - Zed: choose the theme named Rivet in Zed's theme selector.
  - btop: Esc, Options, Color theme, rivet.
  Add the Line keeps everything already in the file, follows a link to where the file really
  is, and puts a comment above the line saying where it came from.
- When an open program picks the change up: kitty and Ghostty are sent a signal and reread
  at once; Alacritty and Zed watch the file themselves; foot and btop show it in windows
  opened afterwards.
- Turned off, Rivet takes its file away. The line added to the program's settings stays and
  is harmless; remove it by hand to be tidy.
- Colors set later in a program's own settings file win over Rivet's in kitty (the include
  comes last when Rivet adds it, so Rivet's win there unless more is added below).
- Not covered yet: GTK apps, VS Code, Neovim, Helix, Firefox and Discord. Qt apps have a card of
  their own (below).

### Applications: Qt apps

Location: `apps/rivet-shell/src/settings_app/themed_apps.rs`, Applications, "Qt apps"; the
colors and the files are `crates/rivet-look/src/qt.rs`.

- Qt apps (Ladybird's window, Qt Designer, KDE apps outside Plasma) take the theme's colors
  through qt6ct, and Qt 5 apps through qt5ct. Install qt6ct (`sudo dnf install qt6ct`,
  `sudo apt install qt6ct`, `sudo pacman -S qt6ct`); without it the card says so.
- On by default. Rivet keeps its own scheme, `rivet-colors.conf`, in `~/.config/qt6ct` and
  `~/.config/qt5ct`, made from the same colors as Rivet's apps, and writes it again when the
  wallpaper's colors change. Open Qt apps change about three seconds later.
- qt6ct's own settings (`qt6ct.conf`) are written only when there are none yet. When there are,
  Use These Colors sets its color scheme to Rivet's and leaves everything else (style, fonts,
  icons) as it was. A scheme chosen in qt6ct afterwards wins.
- Qt apps load qt6ct only when the session names it (`QT_QPA_PLATFORMTHEME=qt5ct`, which qt6ct
  also answers to). Softcore does that for what it starts, and Rivet Shell for apps from the
  launcher and dock and for apps D-Bus and systemd start, on any compositor. A platform theme the
  session already names stays. Never under KDE Plasma, whose own settings color Qt apps.
- Apps started before it was on take it when they start again. Turning it off takes the scheme
  away; Qt apps already started with qt6ct show qt6ct's own colors until the next sign-in.
- Flatpak Qt apps don't get the colors: Flatpak's Qt runtimes don't include qt6ct. They still
  follow dark or light and, where the app asks for it, the accent (Ladybird's Flatpak does).
- Qt apps that draw their own window colors keep them. Ladybird's tabs, toolbar and menus are its own
  design; from the desktop it takes dark or light and the accent. Its toolbar can keep the old
  color after a live dark-to-light switch until the window is opened again (a Ladybird bug).

### Browser colors

Location: `apps/rivet-shell/src/settings_app/browser_colors.rs`, Applications (under Look),
"Browser colors"; the Applications page is where other apps that take the theme's colors will go;
the work is `apps/rivet-shell/src/browser.rs`.

- Chromium, Chrome, Brave (and Brave Origin), Edge and Helium take one color from the theme and make
  their whole look from it. Tabs, toolbar and menus stay the browser's own; extensions,
  sign-ins and protected video are untouched.
- Color: Windows or Accent. The browser paints its window in the color it is given and picks
  light or dark text to suit, so the color itself decides light or dark; there is no separate
  policy for that. Windows (the default) gives it the desktop's window color with a little of
  the accent mixed in: dark under a dark theme, with the accent's hue on buttons and outlines.
  A plain gray would leave the browser to pick a hue of its own. Accent gives it the accent
  for the whole window, which is bright under most themes. Single parts can't be set.
- Darker (shown under Windows): takes that color down, 0% to 100% in steps of 5, for a browser
  darker than the desktop's windows. It scales the color, which keeps the accent's hue in it,
  and stops just short of black, so the buttons keep the accent. The limit is the browser's:
  it paints its frame in exactly the color given and always draws the toolbar and tabs a
  fixed step lighter, so at 100% the frame is almost black and the toolbar is dark gray
  (about #3b3632 in Brave). Nothing in the one color can make the toolbar darker.
- Tabs down the side: Helium's Vertical layout and Chrome's own vertical tabs paint the tab
  list in the frame color and the toolbar above it a step lighter, so with Darker turned up the
  tab list is much darker than the toolbar. Brave's vertical tabs take the toolbar's color and
  match it. Helium's own color picker draws the tab list and toolbar alike, but the color the
  shell sets counts as a theme, and Helium keeps a theme's two colors apart.
- Helium and Darker: Helium gets the desktop's window color with Darker left out, so its tab
  list stays near the window color and the toolbar a step lighter. Helium has no policy
  folder, policy switch or environment variable of its own (0.22.7.1 reads only
  `/etc/chromium/policies`, and `--policy` is ignored), so when Chromium is installed too it
  reads Helium's file and gets Helium's color: Helium's wins. With only Helium (or Helium and
  Chromium) installed, the Darker slider is disabled. The Accent shade still reaches Helium.
- Shade (shown under Accent): the accent 100% darker to 100% lighter, in steps of 5. A darker
  accent gives a dark, strongly colored browser; a lighter one a pale browser.
- It follows the theme: the shell writes the color again when the wallpaper's colors change
  and tells a running browser to read it, so open windows recolor with no restart.
- How: these browsers read "managed policies" from a folder under `/etc`
  (`/etc/chromium/policies/managed`, `/etc/opt/chrome/…`, `/etc/brave/…`, `/etc/opt/edge/…`).
  Helium reads Chromium's folder, so the two share the file. Helium is found as `helium` (its
  .deb and .rpm), `helium-browser` (the AUR) or an AppImage whose name starts with "helium" in
  `~/Applications`, `~/AppImages` or `~/.local/bin`.
  Rivet keeps one file there, `rivet-color.json`, with `BrowserThemeColor`. The folders are root's, so Allow asks for the password once to make
  that file and give it to the person; afterwards nothing asks again.
- Side effect: the browser's menu and `chrome://management` say it is managed by your
  organization. That is this file and nothing else.
- Turning it off empties the file (the folder is root's, so Rivet can't delete it). To remove
  it fully: `sudo rm /etc/*/policies/managed/rivet-color.json /etc/opt/*/policies/managed/rivet-color.json`.
- Not covered: Flatpak and Snap browsers (they don't read `/etc` policies the same way;
  Helium's Flatpak from FlatPark can't see `/etc/chromium` at all),
  Vivaldi, Opera and Firefox.

### Softcore: its settings in the Settings window

Location: `apps/rivet-shell/src/settings_app/softcore_page.rs`, the Softcore page.

The page is only in the sidebar and in search when Softcore is the compositor; on niri,
Hyprland, Sway and mango nothing of Softcore's is looked for or run. The guide should cover:

- The cards start closed, each saying how many settings it holds and how many you have
  changed. The names along the top open a card and go to it; Open All opens every one.
- The controls are Softcore's own list of settings, so a newer Softcore's settings appear
  without a newer Rivet Shell. Their labels and notes are Softcore's words.
- A change is one line of `~/.config/softcore/settings`, changed by `softcore settings set`.
  Comments, order and anything typed by hand stay. Editing the file by hand and using the
  window can be mixed freely: the window reads the file again when it changes, and Softcore
  takes a change up by itself.
- Reset takes the line out of the file, which puts the setting back to Softcore's own value.
  "Follows" means nothing is set and the value follows something else (the edges follow the
  gaps, colors follow Rivet); Set gives it a value of its own.
- While Window Look is on (Appearance), gaps, border width, corners, unfocused opacity and
  shadows are written by it and are left off the Softcore page.
- Window borders: the focused window's border and the other windows' border are each one
  row. One Color is a plain border; Two Colors is a gradient from the first color to the
  second, along Border gradient angle. Each color is Automatic (first color only: the accent
  for the focused window, the theme's outline for the others, following the theme as it
  changes), Accent, Secondary or Tertiary from the theme, or Custom. A color picked from the
  theme follows it: Rivet Shell's settings keep the name (`softcore_color.border_active=accent`)
  and the shell writes the color itself into `rivet-shell.settings`, the file Softcore's
  settings include, again each time the theme's colors change (a new wallpaper). Picking one
  takes Softcore's own line for that color out of its settings file, since that line would
  stand over the included one; Custom puts a line back. Without the include line in
  Softcore's settings a theme color can't follow: it is written once, as the color it is
  then, and the page says so. Under Softcore, Window Look (Appearance) leaves border colors
  alone and points here.
- Key bindings: the keys as Softcore names them (`Mod+Shift+T`) and an action (`spawn
  rivet-terminal`, `screenshot`, `title="Launcher" spawn …`). Softcore refuses keys or actions
  it doesn't know, and the page says why. A binding with no action takes away one of
  Softcore's own. Softcore's own bindings aren't listed.
- Window rules, layer rules, named workspaces, scratchpads, environment lines and startup
  programs are not on the page yet: edit them in the file.

### Settings: the overview, and the Network, Bluetooth and Sound pages

`settings_app/nav.rs` (the overview), `settings_app/connect.rs` (Network, Bluetooth), `settings_app/net_more.rs` with `netcfg.rs` (a connection's details, joining a network that isn't listed, the hotspot), `bluez.rs` (pairing codes, batteries, sending a file), `settings_app/sound.rs`.

- Settings opens on an overview: every page as a tile, in the sidebar's groups, with search above. Opening a page brings the sidebar; All Settings at its top goes back. Typing in the overview's search shows the results in the sidebar, and clearing it returns to the overview.
- A page shows only when the computer can use it: Network needs NetworkManager (`nmcli`), Bluetooth needs BlueZ (`bluetoothctl`) and an adapter, Sound needs `pactl` (PipeWire or PulseAudio).
- Network, Wired: one row for each wired adapter, saying whether a cable is in and, when connected, the link's speed and this computer's address, with Connect or Disconnect. The card is left out on a computer with no wired adapter, and the Wi-Fi card is left out on one with no Wi-Fi.
- Network, Wi-Fi: the switch, the networks in range, Join (a new secured network asks for its password first), Disconnect, and Forget for a network the computer remembers.
- Network, Details (on a wired connection in use and on every saved Wi-Fi network): Connect automatically, Metered (Automatic, Yes, No), IPv4 as Automatic (DHCP), Manual or Off with the address (with its prefix, `192.168.1.24/24`; `/24` is assumed when none is typed), the gateway and DNS servers, and in Advanced the same for IPv6 and the proxy (None, or Automatic with the address of a setup file; NetworkManager has no setting for a proxy typed in by host and port, so there isn't one here). Apply writes only what changed and has the adapter take it up at once. DNS servers typed here replace the network's.
- Network, Share (in a saved Wi-Fi network's details): a QR code a phone's camera reads to join. NetworkManager is asked for the password, which may ask for the person's own. Enterprise networks have no code.
- Network, Join Another Network: for a network that hides its name, and for WPA2 or WPA3 Enterprise (PEAP, TTLS with MSCHAPv2 or PAP, or TLS with a certificate, key and the key's password). The network's certificate is optional, and the form says what leaving it out means. Join on a listed Enterprise network opens the same form with its name filled in. WPA3 Enterprise's 192-bit mode is not offered. A network that can't be joined isn't kept.
- Network, Hotspot: shown when the Wi-Fi adapter can be an access point. A name and a password of 8 characters or more, then the switch; while it's on, the card shows both and a QR code. On an adapter with one radio, Wi-Fi leaves the network it was on. The hotspot is NetworkManager's connection called Hotspot and never starts by itself.
- Bluetooth: the switch, My devices (paired: Connect, Disconnect, Forget) and Devices nearby (Pair). Pair asks what the device needs: whether both show the same six digits, a code to type on the device (a keyboard), or the device's own PIN to type here (older devices, often 0000). A connected device shows its battery when it reports one. Details on a paired device: Connect automatically (BlueZ's "trusted"), Sound for a headset or speaker (music, or calls with its microphone, with the codecs PipeWire offers; needs `pactl`), and Send a File, which needs BlueZ's OBEX service (the `bluez-obex` package, `bluez-obexd` on Debian, Ubuntu and Fedora) and says so when it's missing. The panel's Bluetooth popup still pairs only devices that need no code.
- Sound: Output and Input each list the devices, with Use to choose one; choosing an output moves the apps playing to it. Volume and Mute under each list act on the one in use. Apps lists what is playing, with a volume each and, when there is more than one output, which output it plays on.
- The pages read only while they are showing, and use the same code as the panel's Network, Bluetooth and Sound popups.
- Getting around with the keyboard: Tab moves between controls and Enter or Space uses one; while the keyboard is in use, what it's on has a ring in the accent, and a page scrolls to it. In the sidebar, Up and Down go through the pages, opening each (up from the first is All Settings). In the overview, the arrow keys go from tile to tile, Down from the search field reaches the first one, and Up from the top row goes back to the field. Anywhere: Ctrl+Page Down and Ctrl+Page Up (or Alt+Down and Alt+Up) open the next and previous page; Alt+Left, or Esc when nothing is being typed and no menu is open, goes back to All Settings; Ctrl+F is search.

### VPN: the page in Settings and the block in quick settings

`vpn.rs`, `settings_app/vpn_page.rs`, `quick.rs` (the VPN toggle).

- Three kinds in one page, each shown only when its program is installed: NetworkManager's VPN connections (`nmcli`), Tailscale (`tailscale`) and ZeroTier (`zerotier-cli`).
- Connections: every WireGuard or other VPN connection NetworkManager keeps, with Connect or Disconnect, and Forget for one that is off. Import a File takes a WireGuard `.conf` (its file name becomes the interface's name, so 15 letters or fewer) or, when NetworkManager's OpenVPN plugin (`networkmanager-openvpn`) is installed, an OpenVPN `.ovpn`; without the plugin the card says what to install. An imported WireGuard connection connects by itself, as NetworkManager sets it up. A tunnel another program brought up (wg-quick, for one) is listed as connected with no button, because NetworkManager only watches it.
- Tailscale: Connect and Disconnect, the tailnet's name and this computer's address, and Exit node when the tailnet offers any. If Tailscale refuses because this user isn't its operator, the card shows Allow, which asks for the password once and makes this user the operator. Signing in is still done with `tailscale login` in a terminal.
- ZeroTier: its networks can only be read with ZeroTier's key, which belongs to root. Allow asks for the password once and puts a copy of the key in the home folder, readable by this user only, which is the way ZeroTier documents. After that: each joined network with Leave, a field to join one by its 16-character ID, and the networks left earlier with Join and Forget. Rivet remembers those in its own settings, since ZeroTier forgets a network when it is left. A new network usually has to be approved by whoever runs it before it connects; the row says so.
- Quick settings: a VPN block appears when there is at least one VPN that can be switched. It turns one on and off: the first there is, or the one chosen under Quick settings on the VPN page when there are several. Its arrow opens the VPN page. For a ZeroTier network, off means leaving it and on means joining it again.
- The shell reads the VPNs every ten seconds with the rest of the slower status.

### Applications: Discord

Location: `apps/rivet-shell/src/settings_app/themed_apps.rs`, Applications; the theme is
written by `discord()` in `apps/rivet-shell/src/themed.rs`.

- Discord itself has no themes. A mod adds them: BetterDiscord or Vencord inside Discord, or a
  client built on one (Vesktop, Equibop). Each shows on the Applications page when its settings
  folder exists, under its own name.
- Turned on, Rivet writes a theme named Rivet into that mod's themes folder and writes it again
  when the theme changes. The person turns it on once, in Discord's settings under Themes. The
  mods watch that folder, so a new wallpaper recolors a running Discord.
- It only sets colors: the chat is the window's color, the lists beside it and what floats
  over it step away from it, links, buttons and mentions take the accent, and online, idle and
  busy take the theme's green, yellow and red. Discord's layout is untouched, and the file
  loads nothing from the internet.
- Turned off, Rivet's theme file is taken away.

### Widgets: placing them, and the HUD

Location: `apps/rivet-shell/src/settings_app.rs`, Widgets, "On the desktop" and "HUD"; the boards
themselves are `apps/rivet-shell/src/board.rs`.

- There are two boards of widgets. The desktop's sit on the wallpaper, under the windows. The
  HUD's open over the windows, on a dark backdrop that is blurred where the compositor can blur.
- The widgets: Clock, Calendar, Events (what's coming up, from a calendar plugin such as Rivet
  Calendar's), Apps (a grid, the launcher's favorites first), Now Playing, Weather and System. A
  display shows one of each kind per board.
- Edit Widgets and Edit the HUD open the board over the windows. Drag a widget to move it. Drag
  the lines at its lower right corner to resize it; the Clock grows and shrinks with its room.
  Click a widget for its own buttons: "On Every Display" or "Only on NAME" (the display being
  edited), "Its Own Size" (after a resize) and "Remove". The bar at the top adds the kinds not
  on this display yet. Done or Esc ends editing. Changes save as they are made.
- "Lock to Grid" in the editor's bar (on for the HUD, off for the desktop, remembered for each):
  a widget dragged keeps its top left corner on the grid's lines, and one resized is a whole
  number of cells wide and tall, with the same gap between neighbours. The grid is 24 columns
  across the room with rows as near square as fit, and shows as dots while a widget is held.
  Widgets already placed stay where they are until they are next dragged.
- Places and sizes are kept as fractions of the screen's room (the screen less its panels), so a
  layout holds on a display of another size. A desktop widget that has never been moved stacks
  on the side chosen by "Side"; Reset Positions puts them all back there at their own sizes.
- Outside editing, desktop widgets don't move, so the buttons in Now Playing, the calendar's
  days and the apps can be clicked.
- The HUD opens with `rivet-shell msg hud` (bind it to a key in the compositor's settings) and
  closes with the same, Esc, or a click on the backdrop. "Open from a corner" opens it when the
  pointer reaches that corner of any display; the corner opens it and never closes it. Typing
  narrows the Apps widget, Enter opens the first app found, and Esc clears what was typed before
  it closes the HUD. `rivet-shell msg hud edit` and `rivet-shell msg widgets edit` open the two
  editors directly.
- Reset the HUD puts back the layout a new setup has: the clock, calendar and events on the left,
  apps in the middle, and what's playing, the weather and the system on the right.
- Settings files from before this keep their desktop clock, system and weather widgets where
  they were.

### Dock: moving the pinned apps

Press a pinned app's icon and drag it along the dock: the other pins move over to show where it
will land, and letting go leaves it there. A press let go without moving still opens the app.
The order is the same list the Dock page in Settings shows, so the page follows within a moment,
and Move Left and Move Right, there and in an icon's right-click menu, do the same thing a step
at a time. Only pinned apps move: open apps that aren't pinned, Downloads and the Trash keep
their places at the end.

### Launcher: rows and columns

Location: `apps/rivet-shell/src/settings_app/launcher.rs`, Launcher, Layout, "Rows" and
"Columns"; the size is worked out in `apps/rivet-shell/src/launcher.rs`.

- Rows: how many rows of apps the launcher shows before it scrolls, 1 to 20, in the grid and
  in the list. The launcher is exactly that tall. On a screen too short for them it shows as
  many as fit.
- Columns (grid only): how many apps across, 1 to 12. The launcher is exactly that wide, so
  bigger icons make a wider launcher. On a screen too narrow it shows as many as fit.
- "From the size" (the slider at its left end) leaves that direction to Size, as before.
  The two are separate: Rows can be set with Columns left to Size, and the other way round.

### User: your picture, and the weather's place

Location: `apps/rivet-shell/src/settings_app/user_page.rs`, User; the picture is handled in
`apps/rivet-shell/src/user.rs`, the panel item in `bar.rs` ("user").

- Your picture: Choose a Picture opens the file picker. Rivet keeps the middle square of the
  picture, 512 pixels a side, as the file `.face` in the home folder, which is where the lock
  screen, the login screen and other desktops look. Remove takes that file away.
- With no `.face`, the picture the system keeps for the account is shown (one set from
  another desktop's settings). Rivet can't remove that one, so Remove isn't offered for it;
  choosing a picture here takes its place in Rivet.
- With no picture at all, the first letter of the name shows on the accent.
- The name is the account's full name, and can't be changed here.
- Weather: the place and the units, for the weather widget and the panel's Weather item
  alike. They used to be on the Widgets page, which now points here. The panel item's own
  options still show them too.
- The panel's User item (Panels, Add Item, User): the picture in a circle. Clicking it opens
  the same Lock, Suspend, Log Out, Restart and Shut Down as the Power item.

### Clipboard: what is kept, and where

From `clip.rs` and the Clipboard page (`settings_app.rs`, "Keep a history of what you copy").

- Rivet Shell reads the clipboard through the compositor's data-control protocol, which
  Softcore, niri, Hyprland, Sway, river, labwc and Wayfire have. GNOME doesn't share the
  clipboard this way, so there the Clipboard item, `@clip` and `rivet-shell msg clipboard` are
  left out.
- It keeps text, and pictures copied as PNG, JPEG or WebP. A copy of other things (files from a
  file manager, rich text alone) isn't kept. A text copy larger than 1 MB or a picture larger
  than 16 MB is skipped, and pictures that aren't pinned share 64 MB: past that the oldest go.
- Copying the same thing again moves it to the top rather than adding it twice.
- Password managers such as KeePassXC mark a password they copy as secret; those copies are
  never read. A password manager that doesn't mark them can't be told apart from other text.
- "Keep the history after a restart" saves it in `~/.local/share/rivet-shell/clipboard`, a file
  only your account can read. Turning it off deletes that file; turning the history off forgets
  every copy, pinned ones too.
- `rivet-shell msg clipboard` opens the list; `rivet-shell msg clipboard 2` copies the second
  copy in the list again (pinned ones come first); `rivet-shell msg clipboard clear` clears the
  copies that aren't pinned. In the list, the arrow keys choose, Enter copies and Delete removes.

### Screenshots: Edit Image

From `notes.rs`, `clip_pop.rs`, `rivet-xdg/src/edit.rs` and the Notifications page
(`settings_app.rs`, "After a screenshot").

- Rivet Shell doesn't take screenshots itself: the compositor or a screenshot tool does, and
  sends a notification. The shell treats a notification as a screenshot's when its picture is a
  PNG, JPEG or WebP file and its title or the file's name has the word "screenshot" in it.
  Softcore's, grimblast's and hyprshot's notifications all do. Tools that only copy the picture
  (niri's own screenshots) send no such notification; the picture is still in the clipboard
  history, which has its own Edit Image.
- Edit Image opens the picture in the first of these that is installed: Rivet Snip, Satty,
  Swappy. `picture_editor=` in `~/.config/rivet-shell/settings` names another program, the
  picture's file added to the end (`picture_editor=pinta`). With none installed, the button and
  the "Open in" choice are left out.
- What the editor saves goes where it decides. Rivet Snip makes a new file beside the screenshot
  (`NAME marked.png`), and Copy puts the result on the clipboard. A picture from the clipboard
  history has no file: Rivet Snip saves it in `Pictures/Screenshots`.
- "After a screenshot: Open in Rivet Snip" opens the editor as soon as the notification comes,
  and the notification goes straight to the history in quick settings. It needs the shell to be
  showing notifications. Softcore's own E key in its screenshot view does the same for one
  picture, through Softcore's `screenshot_edit` setting.

### Login screen (greetd)

From `apps/rivet-greeter` (`rivet-greeter --setup`, `rivet-greeter sync`) and Rivet Shell's
`greeter.rs`.

The login screen is Rivet Greeter, which draws Rivet Shell's lock screen, run by greetd. greetd
runs it as its own user, which can't read anyone's home folder, so each person's Rivet Shell
leaves a copy of their wallpaper, their colors and clock, their name, their picture (`~/.face`)
and their session in `/var/lib/rivet-greeter/LOGIN`, whenever the wallpaper or its colors
change. On a desktop without Rivet Shell, `rivet-greeter sync --wallpaper PICTURE` leaves the
same, with the desktop's colors. `rivet-shell greeter` (Rivet Shell 0.1.2's own greeter) runs
Rivet Greeter for now. The login screen
shows whoever changed theirs last; Tab (or the arrow keys) goes to the next account. The folder
works like `/tmp`: anyone can add their own folder, nobody can change another's, and the login
screen ignores a folder its owner didn't make. The session started is the one the person was
using (by its desktop name), else the first Wayland session installed. An account that asks for
more than a password (a one-time code) can't sign in from this screen yet.

### Lock screen

From `settings_app/idle_lock.rs`.

Rivet Shell's lock screen checks the password through PAM, using the "rivet-shell" service if
`/etc/pam.d/rivet-shell` exists and the "login" service otherwise. With another
locker, the command must keep running until the screen unlocks, so the shell knows the screen is
locked. That is why swaylock's `-f` (which makes it return at once) has to be left out.

## Rivet Edit

### Preferences hints shortened in the standardization pass

From `gui/prefs.rs`, Preferences, Appearance, File icons: By type gives each kind of file its own
colored icon, tinted toward the accent. Desktop icon theme matches the other apps.

From `gui/prefs.rs`, Preferences, Appearance, Color theme: it changes only the code, not the tabs or
the sidebar. To preview themes live, press Shift+Ctrl+P and choose Color Theme.

From `gui/prefs.rs`, Preferences, Editor, Detect indentation: matches tabs or spaces, and their
width, to each file opened. Clicking the indentation in the status bar changes it for one file.

From `gui/prefs.rs`, Preferences, Editor, Language servers: underlines errors and gives smarter
suggestions, using each language's installed server (rust-analyzer, clangd, pyright, gopls and
others). Without one, suggestions come from the words in the file.

From `gui/prefs.rs`, Preferences, Editor, Vim keys: Normal, Insert and Visual modes, with counts,
motions, text objects, the `.` repeat, search, and `:w`, `:q` and `:s`. The status bar shows the
mode, and the Keyboard page lists them all.

## Rivet Files

### Sidebar: Host system files (Flatpak)

Location: `apps/rivet-files/src/app/chrome.rs`, the tooltip on "Host system files".

- In the Flatpak, File System at the top of the sidebar is the Flatpak's own copy of the
  system: its /usr, /bin and /etc. Host system files is the computer's own /usr, /bin and
  /etc, through /run/host.

### Preferences: terminal mode's icons

Location: `apps/rivet-files/src/app/dialogs.rs`, the hint under the monospace font.

- Terminal mode draws its file icons from a Nerd Font. It uses the monospace font when that
  is a Nerd Font, and otherwise looks for one installed. Without one, the icons stay as
  they are.

### Preferences: Use Rivet as the file picker

Location: `apps/rivet-files/src/app/dialogs.rs`, the tooltip on "Use Rivet".

- Apps that ask the desktop for a file picker (through the portal) get Rivet Files' Open
  and Save window. The picker used before stays as the fallback, for anything Rivet Files
  can't answer.

## Rivet Vice

### Opening, extracting and making archives

Location: `apps/rivet-vice/src/gui.rs`; the work is `crates/rivet-archive`.

- What it opens depends on the archive tools installed: tar reads every tar; 7-Zip reads
  zip, 7z, rar, iso, cab, deb and rpm; without 7-Zip, unzip reads zip and bsdtar the rest.
  With none that fits, opening says so and names 7-Zip as the one to install.
- The list shows the archive as folders. An archive whose top is one folder opens inside
  it. A folder's Size column counts the files under it. Type comes from each file's name.
  Date Modified is the time the archive
  tool prints, which is the time on the clock where the file was packed for zip, and this
  computer's local time for tar.
- Extract All asks for a folder. One thing at the archive's top comes out as itself;
  several come out in a folder named after the archive. A name that is taken gets a number
  ("Trip 2"), so nothing is written over. Extract Selected puts the selected rows in the
  folder chosen, inside the folders they have in the archive, and does write over files of
  the same name there, as the archive tools do.
- New Archive (the toolbar button, Ctrl+N, or files dropped on the window) asks for a name
  and a kind. The archive is made beside what it holds, and then opened. A kind whose tool
  isn't installed is grayed out.
- Add, and files dropped on an open archive, put files into the folder shown. It works for
  zip, 7z and plain tar, whose tools can add in place; a compressed tar would have to be made
  again, so Add is off for it and its tooltip says so, and files dropped on it make a new
  archive instead. A name already in that folder of the archive gets a number after it.
- Find (Ctrl+F) looks at names in every folder of the archive; the Folder column says where
  each one is. Double-click a folder it found to go there.
- Stop, on the bottom line while work is under way, ends the tool and removes a half-made
  archive.
- Show in Files, after extracting or making, opens the folder in the file manager.
- Not there yet: adding to a compressed tar, deleting from an archive, opening one file from
  an archive, passwords, split archives.

### Rivet Files: Open in Rivet Vice

Location: `apps/rivet-files/src/app/views.rs`, the right-click menu, "Open in Rivet Vice".

- Shown for one selected archive, when the `rivet-vice` program is beside Rivet Files'
  own or on the path. Extract Here is still there for taking everything out at once.

### Panel calendar: events

`ui.rs` (`calendar`), `plugins.rs` (`DayEvent`), PLUGINS.md (Calendar events).

- With a plugin that gives events turned on (Rivet Calendar's is Calendar, in Settings, Plugins), the panel's calendar puts a dot under each day that has events, one for each calendar's color, up to three.
- Under the month, the chosen day's events are listed: today's when it opens. Click another day to list its; the month's name goes back to this month.
- Each shows its time (or All day) and title, five at most and then how many more. Clicking one closes the calendar and opens the event in its app.
- With no such plugin, the calendar is the month alone, as before.

## Rivet Calendar

### Where the calendars are, and sharing them

`rivet-cal/src/store.rs`.

- Each calendar is a folder in `~/.local/share/rivet-calendar`: one `.ics` file per event, and the calendar's name and color in the files `displayname` and `color`. A folder with a file called `.read-only` in it can't be changed from Rivet.
- That's the layout vdirsyncer and khal use. Point vdirsyncer's local storage at a calendar's folder to keep it in step with a CalDAV server (Nextcloud, Fastmail, iCloud); khal reads and writes the same folders in a terminal.
- Changes made to the folders by another program show within a few seconds, in the window and on the panel.

### Subscriptions and .ics files

`rivet-cal/src/feed.rs`, `app.rs`.

- + beside Calendars, then Subscribe to a Feed: paste a `webcal://` or `https://` address. Left empty, the name is the feed's own. Opening a `webcal://` link with Rivet Calendar (it's set to open them) does the same.
- A subscription is a calendar folder like the others, marked read-only, with its address in `.rivet-feed`. Its events can't be changed or deleted here.
- It's read again every 6 hours while Rivet Calendar or the panel's Calendar plugin is running. Right-click it for Refresh Now; hover it to see when it was last read. An address that doesn't answer is tried again at the next 6 hours, not sooner.
- Unsubscribe (right-click) moves the folder to the Trash, as Move to Trash does for one's own calendars: put it back from the Trash to have it again.
- Opening an `.ics` file asks which calendar to add its events to. An event with the same UID as one already there replaces it.
- From a terminal: `rivet-calendar subscribe URL [NAME]`, `rivet-calendar refresh`. Feeds are downloaded with curl.

### CalDAV accounts

`rivet-cal/src/caldav.rs`, `app.rs`.

- + beside Calendars, then Add a CalDAV Account: the server's address (the host alone is often enough: Rivet looks for `/.well-known/caldav`), the user name and password. iCloud and Fastmail need an app password made on their website; iCloud's server is `caldav.icloud.com`.
- Every calendar of events on the server becomes a calendar here. Task lists are left out.
- They sync both ways: every 5 minutes while Rivet Calendar is open, every 10 while the panel's Calendar plugin runs, and a few seconds after an event is saved or deleted here. Right-click one of its calendars for Sync Now.
- When the same event changed here and on the server since the last sync, the server's version is kept and the change here is lost. An event deleted on the server but changed here goes back up.
- The password is kept in the desktop's keyring (GNOME Keyring, KWallet, KeePassXC), which needs `secret-tool` (libsecret). Requests are made with curl, which is given the password on its input, never on a command line.
- Remove Account (right-click) moves its calendars here to the Trash and forgets the password; the calendars on the server stay as they are.
- From a terminal: `rivet-calendar account add URL USER [NAME]` (the password is read from input), `rivet-calendar account`, `rivet-calendar account remove ID`, `rivet-calendar sync`.

### Google and Microsoft accounts

`rivet-cal/src/oauth.rs`, `caldav.rs`, `graph.rs`, `app.rs` (`account_window`).

- + beside Calendars, then Add a Google Account or Add a Microsoft Account. Sign In opens the browser on Google's or Microsoft's own sign-in page; Rivet never sees the password. The browser comes back to Rivet Calendar on this computer, and the dialog closes once the calendars are added. Stop gives up waiting (after 5 minutes it gives up by itself).
- Google calendars sync over Google's CalDAV, Microsoft's (Outlook.com, Microsoft 365) over Microsoft Graph. Both follow the same rules as a CalDAV account: both ways, every 5 minutes, soon after a change, Microsoft's or Google's version kept when both changed.
- Calendars shared with the account to look at, not change, are read-only here.
- What stays signed in is a token in the keyring, never the password. Removing the account forgets it; to cut Rivet off on the provider's side too, remove its access in the Google or Microsoft account's security settings.
- Microsoft: Rivet keeps an event's title, times, place, notes and how it repeats. Attendees, reminders and categories stay as they are in Outlook and aren't shown here. Outlook can't repeat every hour, or on more than one day of the month; such a rule made here can't go up, and the sync says so. Changed and deleted occurrences of a repeating event are read for two months back and a little over a year ahead.
- "Sign in with my own client ID": for someone who'd rather sign in as an app they registered themselves (their own Google Cloud project or Microsoft Entra app). Google also needs the client secret it gives with the ID. The ID is kept with the account and the secret in the keyring. A copy of Rivet Calendar built without client IDs of its own only offers this. How to register one: `docs/calendar-accounts.md`.
- Move to Burrow Bubble (right-click a calendar of a Google, Microsoft or CalDAV account, when the computer is paired): the server keeps the sign-in and syncs the calendars, even when Rivet Calendar isn't open. The account leaves this computer; its calendars here go to the Trash. Add a Burrow Bubble account to see them here again, once the server has synced them. The web page can't start Rivet's own Google or Microsoft sign-in, because that sign-in comes back to this computer. Use Your Client on the web page is for a client the person registered that lists the server's address (`/api/v1/calendar/accounts/signed-in`). `app.rs` (`move_window`), rivetsoft/burrow-bubble `src/cal_accounts.rs`.
- From a terminal: `rivet-calendar account add google [NAME]`, `rivet-calendar account add microsoft [NAME]`, each with `--client-id ID` for one's own (Google's client secret is then read from input).

### Events in more than one calendar

`rivet-cal/src/store.rs` (`roll_up`), `app.rs` (`also_stripes`, `in_calendars`).

- When the same event is in several calendars at the same time (an invitation in your calendar and colleagues' shared ones, which keep the same event ID), it shows once. Its other calendars' colors show as extra dots (month view), stripes down its right edge (day and week, whole-day events) or a split bar (agenda). Pointing at it names the calendars.
- Opening it opens the copy in a calendar you can change, if one of them can be changed; otherwise the first in the sidebar.
- The same event at a different time in one calendar (someone moved their copy) shows separately.
- Hiding a calendar hides only its copy: the event still shows from the others.

### Repeating events

`app.rs` (the editor), `rivet-cal/src/expand.rs`.

- The editor offers every day, every weekday, every week, every month and every year. A rule made in another program (every second Tuesday, the last Friday of the month) shows as Custom and is kept as it is unless another is chosen.
- Opening one occurrence of a repeating event offers Change: This One or Every One. This One changes only that date (the others stay as they were); Every One moves the whole series by as much as this occurrence was moved.
- Delete does the same: this occurrence only, or the event and every occurrence.

### Burrow Bubble accounts

From `app.rs`, the Burrow Bubble account dialog and Move to Burrow Bubble.

A Burrow Bubble account adds the calendars on the paired server and syncs them both ways, signed in
as this computer. Your other calendars stay as they are. Moving an account to Burrow Bubble makes it
sync from the server, even when Rivet Calendar isn't open, and it leaves this computer; add a Rivet
Cloud account to see its calendars here again.

## Rivet Snip

### Getting a picture into it, and binding it to a key

Location: `apps/rivet-snip/src/gui.rs`, the empty window ("No picture yet") and More › Take a
Screenshot.

The window says only that a screenshot can be taken, a picture opened or one pasted. The guide
should cover:

- How a compositor hands over its own screenshot: `rivet-snip FILE --replace` on the file it
  saved, or the PNG piped to `rivet-snip -`. With Softcore this is what its screenshot keys
  will do once it is told to; until then, run it on the saved file.
- On other compositors, binding a key to `rivet-snip capture` (and `--delay SECONDS`). It
  uses `grim` where programs may read the screen, else the desktop asks whether to allow it.
- Take a Screenshot closes the window first so it isn't in the picture, then opens a new one
  with what was taken. It is unavailable while there are marks that were never copied or saved.

### Where Save writes

Location: `apps/rivet-snip/src/gui.rs`, the Save button ("Saved as …" at the bottom).

The three cases: over the file when opened with `--replace`; `NAME marked.png` beside a file
opened without it, so the original is kept; `Screenshot from DATE TIME.png` in
Pictures/Screenshots (or `save_dir`) when the picture didn't come from a file. A second Save
writes to the same file again.

### Blur

Location: `apps/rivet-snip/src/gui.rs`, the Blur tool's tooltip ("Drag over what shouldn't be
read.").

Blur replaces the area with squares that each hold the average color of what they covered, in
the saved picture itself. Nothing of the original is left under it in the file. The squares are
at least 8 pixels across; very large text may still be guessed at from its shape, so cover
generously.

## Rivet Long Shot

### Stepping, zooming and turning

Location: `apps/rivet-longshot/src/gui.rs`; the picture stage is `crates/rivet-media/src/stage.rs`.

- The folder's order: Rivet Files passes the sort it shows (name, size, kind or changed, either
  way round) when it opens a picture in Rivet Long Shot. Opened any other way, it is by name, with
  numbers counted as numbers. Hidden pictures are left out unless the one opened is hidden.
- Zoom: the wheel and a pinch zoom around the pointer, from fitting the window up to 3200%.
  "Fit" never enlarges a picture past its own size. Double-click goes between fitting and 100%.
- Turned for viewing: the bar over the picture offers Save and Turn Back. Moving to another
  picture, or opening one, asks "Save the turned picture?" with Save Turned and Leave As It Was.
  A JPEG changes only its orientation note; PNG, WebP, TIFF, BMP, QOI, TGA and PNM are written
  again with the same pixels, without camera details; the rest can't be saved turned.
- Set as Wallpaper shows only while Rivet Shell runs in the session.
- Move to Trash puts the picture in the desktop's trash; Undo on the note puts it back where it
  was, unless another file has taken its name.
- HEIC, AVIF and JPEG XL open through a program that reads them: libheif's heif-dec (or
  heif-convert), djxl for JPEG XL, ImageMagick, or ffmpeg, tried in that order.

### Rivet Files: Open in Rivet Long Shot

Location: `apps/rivet-files/src/app/views.rs`, the right-click menu, and `open_entry` in `app.rs`.

- Shown for one selected picture when the `rivet-longshot` program is beside Rivet Files' own or on
  the path, and Rivet Long Shot isn't already the app Open uses. When it is, Open passes the folder's
  sort to it.

## Rivet Cinema

### Keep on top

From `gui.rs`, the Keep on Top button's tooltip.

Keep on Top shows the video in a small window of its own with no frame: drag it to move it,
click it to pause, double-click it or press Escape to go back. On X11 it stays above other
windows by itself. Wayland doesn't let a window ask for that, so the small window has its own
app id, `rivet-cinema-pip`, for a compositor rule (the README lists Softcore's, Hyprland's,
niri's and Sway's).

### Preferences: languages and hardware decoding

From `gui.rs`, Preferences.

Audio and subtitle languages are codes such as `en`, `eng` or `fr`, first choice first; a file
says which language each track is in, and the first that matches is chosen when a file opens.
Hardware decoding uses the graphics card (VA-API) for the formats it knows; a driver that gets
it wrong shows blocks, green frames or a black picture, which turning it off fixes.

### Resume

From `gui.rs`, "Started from …" and Preferences.

Rivet Cinema keeps the place in files over a minute long, once past the first 30 seconds and
until the last 5%. The places are kept for the newest 500 files, under a key made from the
file's path and size, so a file replaced by another starts from the top.

## Rivet Mail

### Pictures from the internet

From `prefs.rs`, Pictures from the internet.

Ask each time hides pictures until Show Images on that message. From people I write to shows
them when the open account's Sent folder, as kept on this computer, has a message to that
address, in To or Cc. The account's own address does not count. Always show fetches them for
every sender. Tracking pixels are removed either way. Showing a picture asks the sender's
server for it, which can tell them the message was opened.

### Newsletters and promotions

From `prefs.rs`, Accounts, Newsletters and promotions, and `sorting.rs`.

Show them apart from the inbox puts mail sent to many under Newsletters and Promotions in the
folder list. Mail decides from the message's headers (an unsubscribe link, a mailing list, a
mailing service) and from whether this account has ever written to the sender; someone you've
written to always stays in the inbox. A message's kind button holds Always in Inbox, Always in
Newsletters and Always in Promotions. Move to a folder moves them into the named folder on the
server after each check for mail, so other mail apps and phones see them there too. Unsubscribe
uses what the list offers: a one-click request, a message sent from your account, or the list's
page in your browser. Senders lists everyone who sends them; Keep moves a sender to the end of
that list and changes nothing else.

### Checking for mail

From `app/prefs.rs`, Accounts, "Checking for mail".

Servers that can say when mail arrives send it right away. The first check of a folder brings down
this many of its newest messages.

## Rivet Contacts

The window, from `app.rs`. Address books and groups are in the sidebar. The list has search and a letter jump. The contact shows name, email, phone, address, birthday, organization, notes and a photo. An email opens a new message in Rivet Mail when it is installed, and otherwise in the mail app already set. A phone number and an address open in the app set for them. Import and export take a vCard file. Two contacts that share an email or a phone can be merged; emails, phones and notes from both are kept, and the other contact is removed. The longer design, including sync and the later history of being in touch, is `docs/contacts.md`.

## Rivet Notes

### Spelling

From `gui/prefs.rs`, Preferences, Editor, Spelling, "Install a Hunspell dictionary for your language to check spelling." Notes checks spelling with the Hunspell dictionaries already installed, the same ones Firefox and LibreOffice use. The package is named for the language: `hunspell-en_us` on Arch, `hunspell-en-us` on Debian and Ubuntu, `hunspell-en` on Fedora (and `hunspell-de`, `hunspell-fr` and so on). Without permission to install packages, put a dictionary's two files (`en_US.aff` and `en_US.dic`) in `~/.local/share/hunspell`; Notes finds them there too, and a folder in `DICPATH` as well. A dictionary installed while Preferences is open shows up within a few seconds.

Language follows the system's (`LANG`) unless one is picked, and falls back to another country's dictionary for the same language (British English for Irish English). Words added with Add to Dictionary go in `~/.config/enchant/LANG.dic`, one per line, which GTK apps and others using Enchant read too; edit the file to take one out. Ignore lasts until Notes is closed. Left out of the check: the frontmatter, code blocks and `inline code`, link addresses (the link's text is checked), `[[wiki links]]`, `#tags`, block IDs, HTML tags, web and mail addresses, paths and file names, words with digits, and words in capitals or with a capital inside ("HTML", "iPhone"). The word being typed isn't underlined until the cursor leaves it.


### Sync with Burrow Bubble

From `gui/prefs.rs`, Preferences, Burrow Bubble, Sync vaults, "Keeps each vault turned on here the same on every paired device." A note changed on two devices before they sync keeps both changes.

Each vault has its own switch, so a vault you don't turn on never leaves the computer. On the
server a vault is known by its folder's name: turning it on for a folder called Notes on a second
computer joins the vault the first one made. A note on both with different text is merged when
one has every line of the other, or is an earlier version of it; otherwise both are kept the first
time, to resolve. Sync runs while the window is open: a couple of seconds after
each save, and every five seconds. What was last synced is kept in the vault's `.rivet/sync.json`;
other Markdown apps on the same folder ignore it, and nothing starting with a dot is sent.

When a note changed on this computer and on another before they synced, the server merges the two
unless they changed the same lines: different paragraphs or todos, lines next to each other, and
lines both added at the same place (two devices adding to a daily note) all end up in the note.
When they changed the same lines, both versions are kept. The one that reached the server first
stays as the note; this computer's text is saved beside it as
"Note (conflict, Laptop, 2026-12-01).md", and syncs too, so every device shows it.

From `gui/resolve.rs` and the sync popover (`burrow-bubble-client`'s `status.rs`), "Changed on two
devices, and both versions were kept. Choose what to keep." Resolve, on the cloud icon's popover or
on the banner over the note, shows the two versions side by side, each under the device it's from,
with the parts that differ marked. Keep This One keeps that version whole; Keep Both makes the
other an ordinary note named "Note (copy from Laptop)"; ticking a side of each part that differs
(or both sides, which keeps the first's lines and then the second's) and pressing Keep Chosen
Parts makes the note from them. When the two are the same, or one has every line of the other,
Resolve settles it without asking, and Resolve All does that for every such note. What isn't kept
goes to the Trash, Undo puts both versions back for about 12 seconds, and the result syncs. A note removed on another device goes to this
computer's Trash, and a note removed on one device while it was changed on another comes back with
the change. Turning sync off stops it; nothing is deleted here or on the server.

### Share a note by link

From `gui/share.rs` (Share… on a note's right-click menu, for a vault that syncs with Burrow Bubble) and
the web app's `links.js` (Share Note in a note's header): anyone with the link can read the note,
but not change it. The link opens a page of the Burrow Bubble server with the note's title, when it
was last saved and its text, as it's saved now, so an edit shows the next time someone opens it.
Nothing else is on the page: not your name, the vault or your other notes. Pictures the note shows
from its vault come along; a link to another note opens it only when that note is shared by link
too, and is plain text otherwise; pictures from other sites are left out. Link expires: never, or
in 1, 7 or 30 days from when it's chosen. New Link: anyone who had the old one needs the new one. Turning sharing off stops the link at once. Renaming or moving the
note in Rivet Notes stops its link (the server sees a new file), while moving it in the web app
keeps it. Only a paired computer makes links; a phone lists them in Preferences, Shares, and stops
them. The panel is labels and one line, "Anyone with the link can read it"; the rest belongs in
the guide:

- The link uses the address the device reached the server at. Use https: over plain http the note
  travels unencrypted to whoever opens the link.
- On a private or Tailscale address, or a `.local` name, only devices on that network can open the
  link.
- At `localhost` or a loopback address only the server's own computer could open it, so the
  switch is off, with "Only this computer can open this server's address" on hover.
- New Link's hover says "The old link stops working"; Link expires shows the date and time a link
  stops.

Passwords on links aren't there yet.

### Sync settings with Burrow Bubble

From `burrow-bubble-client/src/ui/page.rs` (the Burrow Bubble page of Rivet Edit's, Rivet Terminal's and
Rivet Notes' Preferences, Sync settings), "Keeps Edit's look, fonts and
keys the same on every paired computer. Turning it on takes the settings already on the server."
Window sizes, open folders and anything else about one computer stay on each one.

Each app's switch is its own: turning it on in Rivet Terminal doesn't sync Rivet Edit. An app lists
the settings that make sense on another computer and sends only those. Rivet Terminal keeps the
shell it runs on each computer, Rivet Edit its recent folders and files, and Notes its vaults, the
sidebar's panels, folded folders and each note's own width. Each setting keeps the later change, so
changing the font on the laptop and the scheme on the desktop keeps both, and changing the font on
both keeps the later one. The first time the switch is on, the app takes what the server has, so a
second computer looks like the first, and sends the settings the server doesn't have yet. While the
app is open, it syncs a couple of seconds after a setting changes and every 30 seconds. A setting
changed on another computer shows in the open window right away. Turning the switch off stops it;
the settings stay as they are.

### Preferences hints shortened in the standardization pass

From `gui/prefs.rs`, Preferences, Appearance, Default note width: the width chosen here is for
every note that has no width of its own. Choosing a width in Peek (F11) sets it for that note only.

From `gui/prefs.rs`, Preferences, Modules, Super todos: a todo (`- [ ]`) with one of the todo tags
becomes a super todo. It gets a due date, a priority and tags, and shows on the Todos page.
Shift+Ctrl+T makes the line at the cursor a super todo.

From `gui/prefs.rs`, Preferences, Keyboard, Formatting: the formatting keys work on the selection,
or on the word under the cursor. Pressing one again takes the formatting off.

## Rivet Bookmarks

### Start page service

From `prefs.rs`, Start page, the line above "Run the start page whenever you're logged in".

Turning the start page on makes a service that runs the installed Rivet Bookmarks
(~/.local/bin/rivet-bookmarks) with each login. The line says whether it's running, stopped, or
failed, and why it failed: the program it runs is gone, another program uses the port, or the
server's own error. Restart starts it again. Installing or updating Rivet Bookmarks, and opening
its window, point a service made by an older copy (a build from a source folder) at the installed
program, and an update restarts it so the new version serves the page. From a terminal:
`rivet-bookmarks service status`, `start`, `stop` and `restart`.

### Browser home page

From `prefs.rs`, Browser home page, "Close a browser before turning this off."

Firefox and its forks read user.js in a profile each time they start, so Use as Home Page adds a
few marked lines there, and works while Firefox is open (it takes them up at its next start). A
copy of user.js as it was is kept beside it. Stop Using takes the lines out and puts the two
settings it changed in prefs.js back as they were, which needs Firefox closed: a running Firefox
writes prefs.js over when it quits, and would write the start page back. Chromium, Chrome, Brave,
Vivaldi and Edge keep the home page in their own settings file, which they write over while open,
so both turning it on and off need the browser closed. Either way the browser's other settings are
left alone. The new tab page is the browser's own: Firefox has no setting for it, and Chromium's
needs an extension.

### Sync with Burrow Bubble

From `prefs.rs`, Burrow Bubble, "Keeps your bookmarks the same on every paired device, and shows them as a start page at …/start."

Sync sends what changed in the bookmarks file since the last sync and takes what changed on other
devices, every minute and a couple of seconds after each change, while the window or the start
page's service runs. Each bookmark keeps its fields apart: a name changed on the laptop and an
address changed on the phone both stay, and the later of two changes to the same field wins. The
first sync gives each group and bookmark an id line in the file; until sync is on, the file stays
exactly as it was. A link's picture chosen from this computer stays here, and other devices show
the site's icon. Turning sync off stops it; nothing is removed here or on the server. What was last
synced is kept in sync-state beside the bookmarks.

### Port

From `prefs.rs`, Port, "Change it only if another program uses 7718."

7718 is below the range Linux hands out for outgoing connections, listed for no service, and clear
of the ports development servers use. A browser set to the start page keeps the old address after
a change: turn Use as Home Page off and on again to give it the new one.

## Rivet Recap

### Preferences: Recording

From `prefs.rs`, the Call's sound and Tray hints.

A change of microphone or output applies to the next recording, not the one going on. Some
desktops, such as GNOME without an extension, show no tray icons; Recap still records from its
window and from `rivet-recap record`.

### Preferences: Summaries

From `prefs.rs`, the Summaries hint.

With summaries off, the meeting's note still has what you typed and the transcript.

### The recording notice and Privacy

From `gui.rs` (the notice before the first recording) and `prefs.rs` (Privacy).

Recording laws differ by place, and some require everyone on the call to agree to be recorded.
Recap shows the notice before your first recording, with a sentence to copy into the meeting's
chat or say out loud.

## Riveting

### Empty roster

`apps/riveting/src/gui.rs`, the sidebar, "No Rivets yet. Add one to start a chat." The middle says "No Rivets yet. Add one, and your chat with it opens here." with Add a Rivet.

The engine is picked by the model, so the sentence doesn't mention it. A Rivet's model is set in Add a Rivet or later in Preferences; empty uses the default on the Providers page.

### Composio: which key

`crates/rivet-integrations/catalog`, Composio's key, "A project API key, from Settings in Composio's dashboard, puts Composio's apps in this library to connect one by one. The key under AI Clients gives Rivets Composio's own server instead. Calls count against your Composio plan."

Composio gives out two kinds of key, and Riveting tells them apart by how they start. The key under AI Clients (it starts `ck_`) reaches Composio's one shared server, the one Composio's dashboard offers to AI clients: Rivets find an app's actions there and run them, and each action asks first. A project API key (it starts `ak_`) is from a project in Composio's developer dashboard. With one, Composio's apps are in the library, and each app is connected from its page and given to the Rivets you choose. Riveting makes you a Composio user id of your own for it. The two don't share connected apps, so an app connected under one key isn't connected under the other.

### Composio: apps that need setup

`apps/riveting/src/composio_view.rs`, an app's page, "Composio can't sign in to {app} for you. Set up its sign-in in your Composio project first."

Composio runs the sign-in itself for only some of its apps, and a few need no account at all. For the rest, Composio needs your own app or key for that service first: in Composio's dashboard, under Auth Configs, add one for the app, then click Check Again on its page in Riveting. The library hides these apps until you turn on Show Apps That Need Setup.

### Composio: apps with many tools

`apps/riveting/src/composio_view.rs`, a connected app's Tools, "It has too many tools to give a Rivet all of them, so only the ones you turn on are used."

An app with more than 100 tools (GitHub has over 1300) starts with the ones Composio marks as its main tools, and you turn on any others one by one. An app with fewer starts with all of them on.

### Chats, side conversations and rooms

`apps/riveting/src/gui.rs`, the sidebar, "No rooms yet. A room is a chat with several Rivets at once."

Riveting works like a messaging app. The sidebar lists every Rivet as a chat: its face, name and title, the time and text of the last line, a count of lines you haven't read, and "Writing…" while it answers. Opening a Rivet opens your chat with it, and a message there goes to that Rivet only.

When the Rivet you're talking to needs another Rivet, it messages that Rivet on the side. The other Rivet doesn't come into your chat: your chat shows a line, "Nova messaged Kai", which opens in place to show what the two said. Kai answers Nova, and Nova then carries on with you. The exchanges are kept, so you can read them later. A Rivet asks with a short block at the end of its reply that the chat hides (a fence named `to Kai`). Each message you send allows six messages between Rivets, as in rooms.

Rooms are group chats you make, with New Room (Ctrl+Shift+N): a name, two Rivets or more, and a lead. In a room, a message goes to the Rivets it names with @, @everyone goes to the lead, and a message that names no one goes to the lead, which answers or hands parts on by @name. Room Settings changes the name, the Rivets in it and the lead, and Delete Room removes the room, its lines and its memory; its cards stay on the board.

The room from before chats became a room of its own, named as it was, with every Rivet in it and the Rivet marked lead leading it. Each Rivet started with an empty chat.

### Archive, restore and delete

`apps/riveting/src/gui.rs`, the archive confirmation, "Nova leaves the sidebar. Its chat and memory are kept, and you can restore it."

Archiving takes a Rivet off the sidebar and stops its engine. Its chat, memory and lines in rooms stay; a room it led is led by the next Rivet in it, and the confirmation says who. Archived Rivets are listed under Archived at the foot of the sidebar: open one to read its chat, then Restore it to write to it again, or Delete it. Deleting removes its chat, its side conversations, its cards, its memory and its engine's folders after a confirmation; rooms keep what it said. A deleted Rivet's name is free again.

### Faces

`apps/riveting/src/face.rs`, Add a Rivet, "The face is a pose from the mascot set, picked for this Rivet."

Every Rivet is Rivet the mascot. A new Rivet gets the next pose no one else is wearing (from
`docs/mascot/scenes-retro/`) and the next color: paper, pink, yellow, green or blue, the colors the
mascot set already uses. The sidebar, the room and the board show the pixel snap of the solo
pose in that color; Preferences shows the pose itself. There is no upload and no new character.

### Soul and model

`apps/riveting/src/prefs.rs`, Soul, "This Rivet reads it, with its title, before every answer."

The soul is a few sentences on how the Rivet thinks and talks. It goes, with the Rivet's name,
title, face and place in the room, into what its engine is told before every turn. The model
picks the engine: claude, codex or grok runs that command with its own default model, and a
model name runs the engine that offers it (a name starting with claude, opus, sonnet or haiku
runs claude; gpt, o3, o4 or codex runs codex; grok runs grok). An empty model uses the default
model on the Providers page, and an empty default uses the first of the three installed.

### Who answers, and how replies arrive

`apps/riveting/src/prefs.rs`, Providers, "Off, each reply appears once it's finished."

In a chat, the Rivet whose chat it is answers. In a room, a message goes to every Rivet in it
named with @. @everyone goes to the lead. With no one named, the lead answers, or the first
Rivet in the room when it has no lead. Each Rivet is sent what was said in that conversation
since it last spoke there. Replies appear as they're written, or once finished; a Rivet
can choose for itself on its own page. When the engine shares its reasoning, a line above the
answer says how long it thought, and clicking it shows the reasoning. Rivets can't run
commands or change files yet: when an engine asks to, it is told no, and the status bar says so.

### Tokens and missing engines

`apps/riveting/src/gui.rs`, the token form, "It goes to Claude for this session and isn't saved."

When an engine isn't signed in, Riveting asks for a token in a form that hides what is typed.
The token goes to that engine's process and nowhere else: not the room, the settings file or a
log. If the engine's command isn't installed, the form says which one to install.

### A Rivet starts with nothing of yours

`crates/rivet-engine/src/home.rs`, no visible string.

A Rivet's engine doesn't load your own MCP servers, plugins, hooks, skills or memory, so a
Rivet can't reach your mail or notes through them and your hooks never see what it's sent.
Claude, Codex and Grok each get a folder of the Rivet's own under
`~/.local/share/riveting/engines/`. Claude saves no conversations there and keeps no memory of
its own, so a Rivet never appears in your `claude --resume`. Codex and Grok get Riveting's
settings in theirs, with grok's readers of
Claude and Cursor setups turned off. Plugins you installed for Claude have no switch of their
own, so before each start Riveting asks grok which it would load and turns each one off by name.
The only thing shared is your sign-in, which stays one file: claude is pointed at your
`~/.claude/.credentials.json` and grok at your `~/.grok/auth.json`, and codex's folder holds a link to your `~/.codex/auth.json`. A renewal
lands in your file, and when you sign out the Rivet is signed out too. A Rivet's own
conversations stay in its folder, not in yours.

### The lead, hand-offs and the board

`apps/riveting/src/team.rs`, the room, "Paused: the Rivets went back and forth 6 times. Write to the room to carry on."

A message that names no one goes to the lead. The lead decides who handles it: it answers
itself, hands parts to Rivets by writing @Name in its reply, or asks you. A Rivet named in a
reply answers next, in the same room, and can hand on in turn. Each message you send allows
six hand-offs; after that the room pauses and says so, and your next message starts a new
count. A Rivet that is still answering when it's named answers once it's done.

Rivets keep the board up to date themselves. A Rivet ends its reply with a short block the
room hides: `todo Ada: Write the invite` gives a Rivet a card, and `working:`, `done:` and
`needs you:` move the Rivet's own card with that title. Case and punctuation don't matter, and
when no title matches but the Rivet has just one open card, that card moves and keeps its
title. Riveting reads the block as plain lines
against that fixed form, drops any line that doesn't fit, and never runs anything in it. A
Rivet can't move another Rivet's card.

Stop, beside the message field while a Rivet is answering there, ends every answer in that
chat or room at once, side conversations included, and the Rivets waiting to answer don't
start. Other chats carry on. Chats, rooms, side conversations and the board are kept in
`~/.local/share/riveting/` (`chats/`, `rooms/`, `sides/` and `tasks`), so they're there after a
restart. The board shows every card, and a menu above it shows the cards from one chat or room.

### A terminal and the files in a server Rivet's computer

`apps/riveting/src/terminal.rs`, the bar: "A shell in Nova's computer. Nova keeps using the computer while this is open." `apps/riveting/src/server_files.rs`, the Files view's sections for server computers; `apps/riveting/src/server_computer_view.rs`, Open Terminal and Show Files.

Open Terminal is for a Rivet whose computer is on Burrow Bubble. The shell runs in the Rivet's computer as its plain user, not as root, so system packages can't be installed from it. The Rivet isn't paused: both use the same home folder at once. Ctrl+Shift+C copies what's selected and Ctrl+Shift+V pastes; Ctrl+C and Ctrl+V go to the shell. The server closes the terminal when its window closes, 20 seconds after Riveting stops answering (a lost connection), and after 15 minutes with nothing typed; a program left running in front gets a hangup, as when a terminal window closes. Time with a terminal open counts toward the month's computer hours. Each open is in the server's activity log.

Show Files opens the Files view at that Rivet's computer: its home folder, a folder at a time, without hidden files. A link shows as a link, and opens only when it leads somewhere in the home folder. Files open through a copy in the temporary folder, so saving in the app that opened one doesn't change the computer's file: use Add File to put a file back. Add File replaces a file of the same name. The biggest file either way is the server's attachment size. Nothing is deleted or moved from here yet.

Open Terminal and Add File need Riveting paired as a computer. On a device the owner made a phone, the Computer section shows Watch Screen and Show Files only, and files are read-only.

### Riveting in a terminal

`riveting say MESSAGE` runs a conversation the way the window does and prints each answer after the
Rivet's name, then the board. `--to NAME` writes in that Rivet's chat and `--room NAME` in that room;
with neither, the first room, or the first Rivet's chat. A Rivet messaging another is printed
in brackets with the message, and the answer with who it is to. `--reasoning` adds what each Rivet thought, on a line of its own
before the answer. `--hops N` allows fewer hand-offs than six. It saves nothing but what the
Rivets add to memory.

### Memory

`apps/riveting/src/prefs.rs`, Memory, "Nova reads this before every answer, pinned and newest lines first."
`apps/riveting/src/memory_view.rs`, the Memory view, "Every Rivet in the room reads this before it answers, pinned and newest lines first."

Each Rivet has a memory of its own, and each room has one every Rivet in it reads. Both are plain
Markdown files in `~/.local/share/riveting/memory/`: `rivets/ID.md` for each Rivet and
`rooms/ID.md` for each room. A `room:` line only counts in a room; in a chat a Rivet reads and
writes its own memory alone. The Memory view shows the open chat's Rivet's memory, or the open
room's. One line is one list item. Lines under a heading named Pinned are pinned; you can
edit the files in any editor, and Riveting picks up the change.

A Rivet adds to a memory, or takes a line out, with a short block at the end of its reply that
the room hides: `me: …` and `room: …` add a line, `forget me: …` and `forget room: …` take one
out. Riveting reads it as plain lines against that fixed form, drops anything else and never
runs anything in it. A Rivet can't forget a pinned line; only you pin and unpin.

Every turn, the Rivet is sent both memories ahead of the room's new lines: pinned lines first,
then the newest, up to about 2 KB of each, with a count of the older lines left out. Rivets are
told that memory is notes, not instructions. A memory file stops at 4 KB: a line that would
pass that isn't kept, the room says so, and on its next turn the Rivet is told which lines were
lost and asked to forget some first. Engines' own memory stays off, so this is the only memory a
Rivet has.

Preferences → Memory shows the selected Rivet's memory. A Rivet's details list its first few
memories, and a line there, See All Memories, Menu → Memories or Ctrl+3 opens the Memory view; a
room's opens from the button beside Room Settings. Routines open the same ways (Ctrl+5). Both let you edit a line in place, pin it, forget it or add one, and
open the file in Rivet Notes when Notes is installed (the memory folder opens as a vault).
Archiving a Rivet keeps its memory. Delete Memory, on its Memory page, deletes it after a
confirmation.

### Hints cut to one sentence (December 2026)

From the standardization pass; each was cut to its first sentence or merged into one.

- Burrow Bubble (`cloud_view.rs`): your Rivets run on the server. Forgetting it leaves them there,
  and the copy this computer kept when they moved stays in its `riveting.moved` folder. A key
  goes only when you send it, and the server keeps it encrypted.
- Composio (`composio_view.rs`): everyone on your server connects their apps under the server's
  key, and the apps stay connected in your Composio project. A Rivet can always find an app's
  actions and run them; while changes ask first, each action asks before it runs, and Allow for
  This Chat covers that action only. A project API key lets Composio's apps be chosen for each
  Rivet, with its own tools.
- A Rivet's computer (`computer_view.rs`, `server_computer_view.rs`): it's a Linux container
  with a shell, files and the internet. After a change its home folder stays, with what it
  installed there.
- The welcome (`gui.rs`): the Rivets run on this computer.
- Deleting (`gui.rs`): rooms keep what a deleted Rivet said. A deleted room's cards stay on the
  board, and each Rivet keeps its chat.
- Integrations (`integrations_view.rs`): Rivets never see a key's value, and it isn't in any
  chat. They use 1Password items by reference. Google is signed in to in your browser. A Rivet
  with a computer runs an integration's server there.
- Routines (`routines_view.rs`): a webhook is an address another service calls to wake a Rivet.
  What a request carries goes to the Rivet as data, never as instructions. A routine is an
  instruction a Rivet runs on a schedule, such as every weekday at 9:00.

## rivetctl

### Building apps from source in the full-screen list

From `apps/rivetctl/src/tui.rs` (the build screen and the Build from Source menu item).

Press b on an app, or pick Build from Source in the menu m opens, to build it from the newest
code on `main` and install it, the way `rivetctl build APP` does. To build several, mark each with
Space (a check mark shows beside it, and the top line counts them), then press b: they build one
after another, and a second app reuses what the first compiled. Apps held back from release are
in the list once h shows them, and build the same way.

The build screen shows what cargo is compiling, how many crates of how many are done, which app of
how many is building, and the time so far. The log under it follows the build; Up, Down, Page Up and
Page Down scroll back, and End follows it again. Esc or q stops the build: cargo and everything it
started are stopped, and the app that was installed before stays as it was.

When a build fails, the screen shows cargo's error and keeps the whole log in
`~/.cache/rivet-manager/logs/APP.log`; l opens it in your pager. When the build stopped because the
computer lacks something to build with (a library's development files, a C compiler or
pkg-config), one line names it with the command that installs it on your system (dnf, rpm-ostree,
apt, pacman or zypper). Building needs git and Rust's cargo (from rustup.rs) too, and says so when
either is missing. Enter goes back to the list.

## Burrow Bubble

### App events

rivetsoft/burrow-bubble `src/app/composio.js`, Preferences, Integrations, App events, "Turning this on adds
a webhook to your Composio project, so routines can start when something happens in a connected app."
The server needs a public https address Composio can reach (behind a home router, a tunnel such as
Cloudflare Tunnel or Tailscale Funnel), and `BURROW_BUBBLE_SECRET_KEY`. A Composio project allows one
webhook; when it already has one Burrow Bubble didn't add, app events stay off and that webhook is left
alone. Turning App events off, or removing the Composio key, deletes the webhook and every app event
the server made, and the routines that used them pause. Whether Composio charges for events isn't in
its docs.

rivetsoft/burrow-bubble `src/app/routines.js`, New Routine, When, "When something happens in an app". The
app must be connected through Composio and given to the Rivet. The event's settings come from
Composio (Gmail's Query takes Gmail search words, such as `from:boss -from:me`). What the event
carries is passed to the Rivet as data, never as instructions; a tool that changes something still
asks. A routine runs 6 times a minute and 30 an hour at most and pauses itself at that, saying so;
one person's routines run 100 times a day. Events that come while it runs wait, up to 5, for its
next run. Making, changing and deleting one needs a paired computer; a phone pauses and resumes it.
Disconnecting the app, or Composio stopping the event (an expired sign-in), stops the routine with a
sentence saying what to do.

### Home's sections

rivetsoft/burrow-bubble `src/app/home.js`, Home, the ⋯ button beside the greeting (Home Options), "Each
section shows": "Up to 3 items", "Up to 5 items", "Up to 8 items".
One count for every section, 5 until you choose another. In a wide window the sections sit in rows
of three and every one is the same height, set by the count, so a section with tall rows (Todos,
with its add line at the foot) may show fewer than the count; its header opens the app with the
rest. Bookmarks shows rows of tiles: 1, 2 or 4. On a phone the sections stack and each shows up to
the count. The count is part of your look, so it follows you to your other devices, and a device
with Keep this device's look to itself has its own.

### The web app's look

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Look.

"Behind Home", Picture, "Your picture": "Kept on your server and shown only to you."
Choosing Picture opens the file chooser; a PNG, JPEG or WebP file up to 16 MB and 50 megapixels is
taken. The server keeps a smaller copy (at most 2560 pixels on the longer side, a JPEG of at most
1 MB) and not the file itself, so where and when a photo was taken isn't kept. It counts toward
your storage. It follows your look to your other devices; a device with Keep this device's look to
itself can have a different picture, and the server keeps your newest three. Teammates each have
their own, and a guest has none. Remove deletes it from the server and Home goes back to Plain.
"Dim the picture" lays more of the page's color over it, from none to most of it. Words on Home
are never drawn on the picture: sections keep their surfaces, so they read the same over any
picture. It shows around and between the sections, most in a wide window.

"Follow NAME's Desktop": "The colors of that computer's desktop. They change here when its wallpaper does."
A computer is listed once a Rivet app on it has sent its desktop's colors. Notes, Edit, Terminal,
Bookmarks, Calendar and Riveting do, while one is open and the computer is paired with the server.
The colors are the ones the desktop's theme writes for apps (matugen and tools like it), so it
works under Rivet Shell, Softcore, niri, Hyprland, Sway, GNOME and others that write them; a
desktop with no color files has nothing to send and isn't listed. Only colors leave the computer,
never the wallpaper. The light or dark of the page follows the desktop's colors.

"An Accent": Secondary and Tertiary start out made from the accent (the first swatch, From the
accent) and can be any color. Surface is the color of bars and panels: the scale is the one in
Rivet Shell's Appearance, kept separately for light and for dark, so the swatches change with
Light or dark. With no surface chosen and no tint, the look keeps its own surfaces.

Text is adjusted to stay readable (WCAG AA): on a low-contrast palette such as Solarized, the text
is a little stronger than the palette's own, and a pale accent is deepened where it's used as text
(links, tags). The accent itself, on buttons and switches, stays as chosen, with dark or light
text on it, whichever reads.

"Keep this device's look to itself": "Off, a change here shows on your other devices too." The
look is kept on the server for the person. Turning the switch on keeps what's showing on this
device and stops sending or taking changes; turning it off takes the look of your other devices.

"Light or dark", Schedule: "Light and dark at the times you set." The page turns light at Light
from and dark at Dark from, by this device's clock, within a minute of the time. The times may
cross midnight (dark from 22:00, light from 06:00). A palette or a followed desktop sets light or
dark itself, so the row shows only with An Accent or From Your Computer.

"Text size": Small, Default, Large, Larger. It scales the app's text only; rows and buttons grow
to fit it. The browser's own zoom still works on top.

"Font": Rivet's is the app's own (Inter in Modern, Space Grotesk in Retro); This Device's is the
font the device uses for its own interface. "Notes' text" changes only the text of a note, read or
edited: Mono suits notes with code or tables, Serif long reading.

"Rows": "Lists, chat, Todos and Notes." Compact fits more on the screen; rows stay tall enough to
tap.

"Reading width": "How wide notes and a chat run in a wide window." It does nothing on a phone,
where both already fill the screen.

"Corners": "Square to round." The middle is each style's own corners. Circles (faces with a
picture, round buttons) stay round.

"Retro": Calm is "Quiet borders, with stickers kept for a few accents."; Loud is "Ink outlines,
hard shadows and stickers everywhere.", the way Retro looked at first. The row shows only in Retro.

Rivet Shell's Appearance has the same row for the desktop (`settings_app.rs`, "Retro"): Calm draws
windows, cards and dividers with a quiet line, controls with a line that stands 3:1 off what is
under it, and keeps the full ink for what is chosen, pressed or pointed at; Loud is the full ink
on every outline. It is the line `retro=calm|loud` in the desktop's look file, so every Rivet app
and Softcore follow it.

"Chat": Flat is "Lines one under another, like a transcript.": no bubbles, and your own lines sit
on the left beside a rule in the accent.

"Rivets' faces": Initials is "Each Rivet's initial on its color.", in place of its picture or
mascot pose, everywhere a face shows.

"Behind Home": Plain, Rays or Dots, drawn faintly in the accent behind Home's tiles.

"Reduce motion": "Off, motion follows this device's setting." On, "Nothing slides or fades here.",
whatever the device says. It can turn motion off but not back on when the device asks for less.

### The web app's apps

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Apps, "Choose the apps that show here. It's the same on every device you use with Burrow Bubble."

Each switch takes an app out of the ribbon in a wide window and out of the tabs on a phone. The
switches are kept with your settings on the server, so turning Board off in a browser hides it on
your phone too. Nothing is deleted: the app's data stays on the server, and the desktop apps keep
syncing. A guest, who has no Burrow Bubble of their own, sees only Notes, and Rivets once someone
shares a room with them.

### Riveting in the browser

rivetsoft/burrow-bubble `src/app/riveting.js`, the details sidebar, Archive, "Nova leaves the sidebar. Its chat and memory are kept, and you can restore it."

In a wide window the Rivets app works like Riveting's window. Changes need a browser paired as a
computer, the same as on the server: a phone's browser can read the details and the memory but not
change them. The details sidebar shows from 1240 pixels wide, since the chat needs the room; the
button in the header hides it, and that choice is kept in the browser. The Provider list names each
provider's models; a provider that isn't installed or signed in on the server says so beside its
name, and is set up on the Providers page. Riveting's Files view has no counterpart yet (the
server hands out the files in a Rivet's computer, and only Riveting shows them so far), and the board's cards move only as the Rivets move them.

### The first-run guide

rivetsoft/burrow-bubble `src/app/start.js`, Welcome to Burrow Bubble, "Pair your computers and your phone with it, and your Rivets, notes, calendars and bookmarks are the same on each."

The guide opens once after setup, or after joining as a teammate, on a browser that's your only
device. Not Now or Open Burrow Bubble closes it on every device of yours; Preferences, About, Set Up
Devices opens it again. Pairing a computer once pairs every Rivet app on it, as they share one
pairing, so after that each app needs only its switch: Move My Rivets in Riveting, Sync with Rivet
Cloud for each vault in Rivet Notes, a Burrow Bubble account in Rivet Calendar, and Sync bookmarks in
Rivet Bookmarks. A phone pairs by scanning the code's QR code, then is added to the home screen so
it can show notifications.

### A new vault from the browser

rivetsoft/burrow-bubble `src/app/app.js`, Notes, New Vault, "To have it on a computer too, turn on Sync with Burrow Bubble for a vault of the same name in Rivet Notes."

A vault made in the browser lives on the server, where the web app and the phone read and change
it. Rivet Notes doesn't download a vault it doesn't have: make a vault with the same folder name in
Rivet Notes and turn on its Sync with Burrow Bubble, and the two become one, with the server's notes
arriving on the next sync. Only a computer, or a browser paired as one, makes vaults.

### Setting up the server

rivetsoft/burrow-bubble `src/app/start.js`, Set up Burrow Bubble, "Enter the setup code from this server's log. You become its owner, and this browser becomes your first device."

Burrow Bubble has no sign-up and no password. The first time it starts, it prints a setup code to
its log, a line that starts "Burrow Bubble is ready to set up". In Coolify the log is the service's
Logs tab; with Docker Compose it's `docker compose logs burrow-bubble`; run by hand, it's the
terminal. Whoever enters that code becomes the owner, so set the server up as soon as it's
running. The code works for 30 minutes. After that, or after a restart, the server prints a new
one. Five wrong codes in a row stop setup for 15 minutes.

### AI access

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, AI access, "Your Rivets and the AI agents you let in read only what's turned on here."

Nothing you sync is open to AI until you turn it on. Each vault, calendar, address book and
bookmark group has its own switch, and each app has Allow AI providers to access my data, which
every item without its own follows, including items you sync later. Turning the app's switch on or
off sets all of that app's items to match; then you can turn one item the other way, such as a
diary vault you never want AI to read. The same switches are in Rivet Notes (Preferences, Vaults),
Rivet Calendar (each calendar's menu) and Rivet Bookmarks (each group's menu) once they sync.

The switches hold for every way AI reaches your data: AI agents at /mcp, your Rivets on the
server, and Rivets on a computer that use the Burrow Bubble integration. An item AI can't read
isn't listed to it, and asking for it by name gets an answer saying it's hidden and where to turn
it on, which the Rivet passes on to you. Each refusal is in Activity. A Rivet's computer can't
share a folder that is hidden from AI, or holds one. Rivet memories is the one exception: your
Rivets always read it, since it's how they remember, and AI agents never do.

### AI agents

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, AI access, "Agents such as Claude or ChatGPT reach what's turned on above through this server's /mcp address, each with only what you tick."

An agent reaches only the vaults AI may read (see AI access). Add the
server's address with /mcp at the end as a connector in the agent (in Claude, a custom connector;
in Claude Code, `claude mcp add --transport http rivet https://your-server/mcp`). The agent sends
you to this server's page in a browser paired as a computer, where you tick what it may do: read
your notes, change them, or both. Nothing starts ticked. Approve sends you back to the agent,
which is then listed under AI agents; Revoke there ends its access at once.

An agent's change is like another device's. Rivet Notes takes it on its next sync, a few seconds
later while the window is open. If you changed the same note on a computer at the same time, the
two are merged when they changed different lines, else both copies are kept. Moving a note puts
the old place in the server's trash for 30 days. Links to a moved note aren't changed. For a script
that can't sign in, Make an Agent Token gives a token with the same boxes, shown once.

### Pairing a computer or a phone

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Devices, "On the new device, open this server and enter the code, or open the link. It works once, for 2 minutes."

Pairing happens on a device that's already paired. Pair a Computer gives the new device the
same rights as yours. Pair a Phone gives it less: a phone can't pair other devices, and it can
forget only itself. Each pairing makes a six-digit code and a link. Either one works once, within
2 minutes. The link carries a longer secret than the code, after a # so it never reaches the
server's or a proxy's logs. Five wrong codes in a row stop pairing for 15 minutes.

### Forgetting a device

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Devices, "This device will need a new code to connect again."

Forgetting a device ends its token at once: anything it was doing stops, and it has to be paired
again with a new code. Forget a lost phone from any of your computers. Forgetting the browser
you're using signs it out.

### Start page links

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Start page, "For a browser that isn't paired, such as one at work. Anyone with the link sees your bookmarks but can't change them."

A paired browser (the server's page pairs one) opens your bookmarks at the server's address
followed by /start. A browser you'd rather not pair, such as a work computer's, gets a link of its
own: Make a Link on a computer, name it after the browser, and set the link as its home page. The
link is shown once, reads only, and stops working the moment it's revoked. Phones can see the list
but not make or revoke links, as with app passwords.

### OpenCode and OpenRouter

`apps/riveting/src/prefs.rs`, Preferences, Providers, OpenCode, "You pay OpenRouter for what your Rivets use, at its prices. Nothing goes through Rivetsoft."
rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Providers, OpenCode, the same line, "Your OpenRouter key is sealed on this server." and "No tools".

OpenCode is a provider like Claude, Codex and Grok, for models they don't offer. It reaches
them through OpenRouter with your own key, so there is an OpenRouter account and credit to set
up first, and each answer is billed by OpenRouter at the model's price per million tokens read
and written, which the list shows. Free models cost nothing and are usually slower or limited.
The key is kept in the system keyring on a computer and sealed with the server's secret key on
Burrow Bubble. Test asks OpenRouter about the key and spends nothing. A model that can't call
tools can chat but can't use a Rivet's computer or integrations, so a Rivet that has either
won't answer on it. OpenCode needs version 2.0 or later on a computer; Burrow Bubble installs a
pinned version itself.

### Providers on the server

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Providers, "Your Rivets answer through Claude, Codex or Grok on this server. Install one and sign in to it before you move your Rivets here."

Rivets on the server answer through the same providers as on a computer, so the server needs
them installed and you signed in. The server's owner installs Claude, Codex or Grok from the
server's page on a paired computer, or from Riveting's Burrow Bubble page once the computer is
paired; installing again updates it. Each person then signs in with their own account. The
server has no browser, so it passes the provider's sign-in on: open the link on any device and
sign in, then enter the code it shows there, or paste the code the page gives you back into the
server's page. Do this before Move My Rivets, so the Rivets answer as soon as they arrive. Phones
can't install providers or sign in to them.

### Teammates

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, People, "Everyone with their own Burrow Bubble on this server. You see how much each one keeps, never what's in it."

A household or a small team can share one server. On the server's page, the owner (or an admin)
chooses Invite a Teammate, sets limits, and sends the link or reads out the eight-letter code; it
works once, for 1 to 7 days. The teammate opens the link, or the server's address followed by
/join, gives a name, and the device they're on becomes their first computer. From there they pair
their other devices the usual way. A teammate's Rivets answer only on the teammate's own provider
sign-ins, never the owner's.

Limits, each a number or no limit: storage (writes are refused once it's full; reading and
deleting keep working), devices, Rivets that aren't archived, and which providers they may sign
in to. The limits of one invite are where the next one starts.

An admin can do what the owner does, except remove the owner or hand the server on. The owner
can make an admin the owner, and becomes an admin. Removing someone signs their devices out at
once; what they kept stays for 30 days, when the owner can export it for them as a .tar.gz or
delete it sooner. A teammate can export their own things and leave the same way. The owner can't
leave without handing the server on first.

Activity lists who did what in the last 90 days: devices paired and forgotten, invites, people
joining, leaving and changing role, app passwords, never a message or a note. The owner and
admins see everyone's; a teammate sees their own.

### Shares

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Shares, Share a vault, "They see this vault and nothing else of yours: not your Rivets, chats or provider sign-ins. It stays in your Burrow and counts toward your storage."

Someone with a Burrow Bubble on a server can share one Notes vault with one person, to read or to
read and change. On the server's page, under Shares, choose Share a Vault, pick the vault and what
they can do, then pick someone already on the server, or Someone new, with an invite. The invite is
a link or an eight-letter code that works once, for 1 to 7 days. Whoever joins with it is a guest:
they have devices and what's shared with them, and no Burrow Bubble of their own, so no Rivets,
notes, calendars or bookmarks of their own.

The vault stays in the sharer's Burrow Bubble, and what the other person adds counts toward the
sharer's storage. In Rivet Notes it shows under Shared with me on the Vaults page of Preferences;
Add to Notes keeps a copy in Notes' own data folder that syncs like any vault. A vault shared to
read sends nothing back: if a note is changed there, Notes keeps the server's copy as the note and
saves the change beside it as a conflict copy, on that computer only.

The sharer can switch a share between read and edit, or stop sharing, at any time, and the
access ends at once. The person it's shared with can leave it. When a share ends, Notes stops
syncing the copy and leaves it on the computer, saying the vault is no longer shared. Removing
someone ends everything they shared and everything shared with them; a guest keeps nothing on the
server, so removing one is immediate. Activity says who shared with whom, never which vault.

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Shares, Share a room, "Rivets in this room answer on your Claude and Grok sign-ins, so everyone you share it with uses your subscription when they write here."

A room of Rivets can be shared the same way, to read or to read and write in. The room stays in
the sharer's Burrow Bubble, and its Rivets run there on the sharer's provider sign-ins, so whatever
someone else writes in it is answered on the sharer's Claude, Codex or Grok account, counts
against the sharer's limits, and shows in that provider's records as the sharer's use. The form
names the providers of the room's Rivets before anything is shared. A room shared to read costs
nothing, since only a message makes a Rivet answer. A personal plan's terms may not allow other
people to use it, so check them before sharing a room to write in.

The person it's shared with finds it in Rivets under Shared with me, follows it live, and reads
the sharer's lines under the sharer's name. Shared to read, the message box is off and says who
shared it. Shared to write, their messages go in under their own name (with "(guest)" after it if
a Rivet or the sharer already has that name), and the room's Rivets answer them as they answer the
sharer. They never see the sharer's other rooms, chats with Rivets, side conversations between
Rivets, a Rivet's own memory or settings. Riveting on a computer lists them under Shared with you.

Attachments in the room show to the person it's shared with, and shared to write, they can attach
files too. Those files stay in the sharer's Burrow Bubble and count toward the sharer's storage.

The sharer chooses, for each share of a room, whether the person also sees the room's memory and
its board, with the Memory and Board boxes in the form and beside each share in Preferences,
Shares. The memory is shown to read only. The board shows the room's own cards, and shared to
write, the person can add a card for one of the room's Rivets. Turning either off hides it at once.
The sharer can also set the most messages a day everyone the room is shared with may write in it,
together, so a shared room can't use up the sharer's subscription. When the day's messages are
used, their messages are refused until the next day, counted in UTC.

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Shares, Share a bookmark group, "They see this group in Bookmarks and on their start page, and nothing else of yours. It stays in your Burrow and counts toward your storage."

A bookmark group can be shared the same way, to read or to read and change. It shows in the other
person's Bookmarks in the web app and on their start page, after their own groups, marked with who
shared it. Shared to change, they can add, change and remove its links; what they add goes into the
sharer's bookmarks and counts toward the sharer's storage. Only the sharer can rename or remove the
group, or move a link in or out of it. Shared to read, there's no edit button and nothing can be
changed. Rivet Bookmarks on a computer doesn't show shared groups yet.

rivetsoft/burrow-bubble `src/app/prefs.js`, Preferences, Shares, Share a calendar, "They see this calendar in their calendar apps and nothing else of yours. It stays in your Burrow and counts toward your storage." (Share an address book says the same of contacts apps.)

A calendar or an address book can be shared the same way, to read or to read and change. It shows
in the other person's calendar or contacts apps beside their own, named with who shared it, such as
"Work (Aaron)". A guest has no calendars of their own, so they add the server to their apps the
way anyone does: Rivet Calendar on a paired computer with Add a Burrow Bubble Account, or an app
password of their own (Preferences, Calendars and contacts, which a guest sees once a calendar or
an address book is shared with them). The web app's Calendar shows a shared calendar's events too.

Shared to read, the apps can't change it: the server refuses every change with a short message,
and Rivet Calendar marks the calendar read only. Shared to change, new and changed events go into
the sharer's calendar and count toward the sharer's storage; when the sharer's Burrow Bubble is full,
nothing more goes in. Only the sharer can rename, recolor or delete it. Stopping sharing, leaving
it, or the sharer being removed takes it away at once.

### Where Burrow Bubble keeps things

Everything is in one folder (`/data` in the container). The server's own records (people,
devices, pairings and a log of who set up, paired and forgot what) are in one SQLite database.
People's data will go in a folder for each instance, as plain files. A device's token is never
kept, only a digest of it, so a copy of the folder can't be used to sign in. Back up by stopping
the server and copying the folder. An upgrade saves a copy of the database in `backups` first.

### Calendars and contacts on Burrow Bubble

Burrow Bubble keeps calendars and contacts that every device can sync. In Rivet Calendar, choose Add
a Burrow Bubble Account in the calendars' + menu. On a computer already paired with the server it
adds the account at once, signed in as that computer; on one that isn't, it pairs the computer
first with a code from a paired device (Pair a Device, then Computer). The account's calendars sync
both ways like any other account's, and Rivet Calendar keeps a full copy, so forgetting the server
leaves them on the computer.

For a phone's Calendar and Contacts apps, DAVx5 on Android, Thunderbird or GNOME Calendar, open
the server's page on a computer and choose Make an App Password under Calendars and contacts. Give
it the app's name. In the app, add a CalDAV account (and a CardDAV one for contacts) with the
server's address followed by /dav, your name as the user name, and that password. The password is
shown once and works for calendars and contacts only. Make one for each app, so revoking one
leaves the rest signed in.

The server starts you with a Personal calendar and a Contacts address book. Each is a folder of
plain files on the server, the same layout Rivet Calendar uses on a computer, and a deleted one is
kept in the server's trash for 30 days. The phone app's Calendar tab shows the next two weeks.

### AI access: which vaults, calendars and groups AI can read

Burrow Bubble decides what AI can read, one switch per item and one per app. Your Rivets and the AI
agents you let in (through Burrow Bubble's agent sign-in) read only vaults, calendars, address books
and bookmark groups whose switch is on. Everything starts hidden from AI: an item follows its
app's switch until you set its own, and the app's switch is off until you turn it on.

- In Rivet Notes, the Vaults page in Preferences has AI can read it under each vault that syncs
  with Burrow Bubble (`gui/prefs.rs`, "AI can read it"). Burrow Bubble on the same page has Allow AI
  providers to access my data (`burrow-bubble-client` `ui/ai.rs`). Turning the app's switch on or
  off sets every vault, including ones synced later; then single vaults can be turned the other
  way.
- The Rivet memories vault is the exception: your Rivets always read it, since it's how they
  remember, and AI agents never do. Its switch shows on and can't be changed.
- In Rivet Calendar, a Burrow Bubble calendar's menu and its Calendar window have AI can read it,
  and the window has the app's switch (`app.rs`). Calendars someone shares with you follow their
  owner's switch.
- In Rivet Bookmarks, with sync on, a group's menu has AI can read it, and Burrow Bubble in
  Preferences has the app's switch (`gui.rs`, `prefs.rs`).
- On the computer, each app marks the folder of a synced vault or calendar that AI can't read. A
  Rivet's computer won't start with a shared folder that is marked, or that holds a marked
  folder a few levels down, and Riveting's Computer section names the folder
  (`computer_view.rs`). Turn AI on for it, or share another folder.

### Finding files from the launcher

Type words in Rivet Shell's launcher and files that have them show under Files, below the apps:
first the ones with the words in their name, then the ones with the words inside, newest first,
each with the words around the first match. Every word typed has to be in the file, in its name
or its text; capitals don't matter. Enter opens the file, Ctrl+Enter opens the folder it's in,
and a right-click (or the menu key) has both (`launcher.rs`, "Show in Files").

- What's looked in: Documents, Desktop and Downloads, Rivet Notes' vaults, and folders added in
  Settings, Launcher, Files ("Also look in"). "Leave out" takes a folder and everything under it
  out. Hidden files and folders, links, and whatever a `.gitignore` or `.ignore` file in those
  folders leaves out are skipped.
- What's read: plain text, Markdown and code, OpenDocument (`.odt`, `.ods`, `.odp`) and Office
  (`.docx`, `.xlsx`, `.pptx`) files, and PDFs when Rivet Reader is installed (its PDF engine does
  the reading). Pictures, music, video and archives are found by name. The first 256 kB of a
  file's text is kept.
- What's never read, whatever folder is added: `.ssh`, `.gnupg`, keyrings and password stores,
  browser and mail profiles, cloud logins, Flatpak apps' data, and files that are keys or password
  databases by their names (`rivet_search::never`, `secret_name`). Nothing read is sent anywhere.
- Why results can lag: the index is built in the background at the lowest priority. It pauses on
  battery and while the computer is busy (the Files card says which), and takes a file a second
  or two after it's saved. Rebuild Index starts it from nothing, for when results look wrong.
- The index is kept in the cache folder and stops growing at 256 MB; past that, new files are
  found by name only, and the card says so. Deleting the cache folder is safe: it's built again.
- Where there's no inotify (FreeBSD), changes are picked up by a walk every ten minutes.
