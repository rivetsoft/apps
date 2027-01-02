# How Rivetsoft's apps fit together

Rivetsoft is a set of separate programs: a compositor (Softcore), a desktop shell (Rivet Shell),
about twenty apps, and Rivet Manager, which installs them. Each one is built and released on its
own, and each one works without the others. They still look and behave like one system.

Installed together (`rivet-desktop`, Rivet Mixtape, or Rivet Manager), they are the Rivetsoft
desktop, and the login screen lists it as one session, Rivetsoft, as it lists GNOME or Plasma.
That session is Softcore started with `XDG_CURRENT_DESKTOP=Rivetsoft:softcore`: Rivetsoft for
what belongs to the desktop (its default apps), softcore for what belongs to the compositor
(its portal routing, startup apps meant for it). Softcore on its own, installed by its own
directions, is listed as Softcore
([Softcore in the Rivetsoft desktop](../apps/softcore/docs/manual.md#softcore-in-the-rivetsoft-desktop)).

That comes from sharing, and they share in three ways:

1. **Code.** The apps are built from the same crates. The look, the toolbar, Preferences and the
   settings file come from one place, so they look the same.
2. **Files on disk.** They read the same plain files: the desktop's colors, calendars, contacts,
   bookmarks, saved connections. One program writes a file and the others follow it.
3. **Programs talking.** They talk through standard desktop channels: D-Bus, the portal, the
   shell's plugin protocol, `softcore msg`.

This page covers each of the three. It then names every part of an app's window and the crate
that draws it, and ends with where this is heading. [AGENTS.md](../AGENTS.md) has the
contributor's version with every path; [Shared crates](shared-crates.md) is the history of how
the code moved into crates.

- [Three ways the apps share](#three-ways-the-apps-share)
  - [1. Code: the crates](#1-code-the-crates)
  - [2. Files on disk](#2-files-on-disk)
  - [3. Programs talking](#3-programs-talking)
- [Anatomy of a Rivetsoft app window](#anatomy-of-a-rivetsoft-app-window)
- [What every app is expected to share](#what-every-app-is-expected-to-share)
- [Target state](#target-state)

## Three ways the apps share

Each way has a different reach when it changes:

- **A crate change** rebuilds every app that uses the crate.
- **A file format change** reaches programs that are already running.
- **A change between two programs** needs both ends updated, because a person may run an old
  version of one with a new version of the other.

### 1. Code: the crates

No app depends on another app. Apps depend only on crates in `crates/`.

At the bottom is `rivet-xdg`, desktop plumbing with no interface: folders, file types, launching,
the trash, the keyring, notifications and the settings file. On top of it sit three crates every
windowed app uses:
- `rivet-look`: the look itself.
- `rivet-kit`: starting the window, and screenshots drawn in memory.
- `rivet-menu`: menus written once.

```mermaid
flowchart BT
  mem["rivet-mem<br/>allocator, caches"]
  xdg["rivet-xdg<br/>folders, file types, launching,<br/>trash, keyring, notify, settings file,<br/>single instance, sizes and paths"]
  look["rivet-look<br/>colors, theme, fonts, icons,<br/>toolbar, tabs, search, status,<br/>prefs, windows, widgets"]
  kit["rivet-kit<br/>window start, screenshots,<br/>software painter, drops"]
  menu["rivet-menu<br/>menus written once,<br/>drawn or exported"]
  mem --> xdg
  mem --> kit
  xdg --> look
  mem --> look
  apps["Every app with a window<br/>Files, Edit, Terminal, Notes, FTP, Manager,<br/>Mail, Calendar, Contacts, Bookmarks, Riveting, Recap,<br/>Snip, Vice, Cinema, Color, Long Shot, Reader, Greeter"]
  shell["Rivet Shell"]
  softcore["Softcore"]
  look --> apps
  kit --> apps
  menu --> apps
  look --> shell
  kit --> shell
  menu --> shell
  look --> softcore
  kit --> softcore
```

Each feature crate holds one subject with no interface, so two apps, or an app and the server,
can share it:

```mermaid
flowchart LR
  subgraph People["People and time"]
    cal[rivet-cal]
    card[rivet-card]
    accounts[rivet-accounts]
    mailbox[rivet-mailbox]
  end
  subgraph Media["Media and documents"]
    media[rivet-media]
    doc[rivet-doc]
    archive[rivet-archive]
    capture[rivet-capture]
    transcribe[rivet-transcribe]
  end
  subgraph Text["Text and terminals"]
    term[rivet-term]
    git[rivet-git]
    md[rivet-md]
    merge[rivet-merge]
    conn[rivet-connections]
  end
  subgraph Rivets["Rivets and the cloud"]
    team[rivet-team]
    engine[rivet-engine]
    computer[rivet-computer]
    integ[rivet-integrations]
    cloudc[burrow-bubble-client]
    marks[rivet-marks]
    spell[rivet-spell]
    usage[rivet-usage]
  end
  lock[rivet-lockscreen]
  install[rivet-install]

  cal --> Calendar & Recap & Cloud[Burrow Bubble]
  card --> Contacts & Mail & Calendar
  accounts --> cal & card & mailbox & integ
  mailbox --> Mail
  media --> Files & FTP & LongShot[Long Shot] & Cinema & Shell[Rivet Shell] & Riveting
  doc --> Reader
  archive --> Files & Vice & doc
  capture --> Recap
  transcribe --> Recap
  term --> Terminal & Riveting
  git --> Edit
  md --> Notes & Mail & Cloud
  merge --> Notes & Cloud
  conn --> FTP
  team --> Riveting & Notes & Cloud
  engine --> team & Cloud
  computer --> team & Riveting & Cloud
  integ --> Riveting & Cloud
  cloudc --> Notes & Edit & Terminal & Bookmarks & Calendar & Riveting & Manager
  marks --> Bookmarks & Cloud
  spell --> Notes
  usage --> Shell & Riveting
  lock --> Shell & Greeter
  install --> Manager & rivet-tui
```

The rule that keeps this healthy: **before writing something an app needs, look in the crates;
before adding to one app something a second app will want, put it in a crate.** The modules of
`rivet-look` are listed in [AGENTS.md](../AGENTS.md#1-code-through-the-crates).

### 2. Files on disk

Every file the apps share is plain text that a person can read and edit. Each file has one owner:
the crate or program that knows its format. Anyone else reads it through that owner's code.

```mermaid
flowchart LR
  wall["Wallpaper chosen<br/>in Rivet Shell"] --> matugen
  matugen["matugen or another<br/>theme generator"] --> colors["~/.config/rivet/colors.css<br/>and the GTK color files"]
  colors -->|"read every 2 s<br/>by rivet-look::palette"| allapps["Every app, the shell,<br/>Softcore"]
  colors -->|"rivet-look::qt"| qt["Qt apps through qt6ct, qt5ct"]

  settings["~/.config/rivet-APP/settings<br/>key=value, one per app"] --> app["That app"]

  calfiles["~/.local/share/rivet-calendar<br/>one .ics per event"] -->|rivet-cal| calapp["Calendar, its shell plugin,<br/>Recap, Burrow Bubble"]
  vcf["~/.local/share/rivet-contacts<br/>one .vcf per contact"] -->|rivet-card| cards["Contacts, Mail, Calendar"]
  bm["~/.local/share/rivet-bookmarks/bookmarks"] --> bmapp["Bookmarks window, start page,<br/>shell plugin"]
  ftpconn["~/.config/rivet-ftp/connections.conf"] -->|rivet-connections| ftp["FTP window and command line,<br/>plain ssh through ssh config"]
  xdgfiles["gtk-3.0/bookmarks, mimeapps.list,<br/>user-dirs, .desktop files"] -->|rivet-xdg| everyone["Every Rivetsoft app,<br/>and other desktops' apps"]
  vdir["vdirsyncer, khal, khard"] <--> calfiles
  vdir <--> vcf
```

The colors are what make "one system" visible. Two seconds after the wallpaper changes, every
running Rivetsoft app has recolored itself, with no restart. The rest of the files let two programs
work on the same things: the Calendar window and its panel plugin, or Contacts and Mail's
address suggestions. Because the folders use the vdir layout, tools outside Rivetsoft (vdirsyncer,
khal, khard) can share them too.

An app's own settings file is its own. Unknown keys are kept, so a file written by a newer
version still loads in an older one.

### 3. Programs talking

When two programs need to talk, they use a standard desktop channel wherever one exists. Rivetsoft
adds only two private channels: the shell's plugin protocol and its `msg` socket.

```mermaid
flowchart TB
  subgraph Apps
    notes["rivet-notes shell-plugin<br/>(and ftp, edit, calendar, color,<br/>mail, bookmarks, contacts)"]
    anyapp["Any app"]
    menuapp["App using rivet-menu"]
    tray["Manager, Recap: tray icon"]
    player["Cinema or any player"]
    files["Rivet Files"]
  end
  subgraph Shell["Rivet Shell"]
    plugins["plugins.rs<br/>panel items, menus, @launcher words"]
    notif["Notification cards"]
    trayhost["Tray"]
    appmenu["App Menu item"]
    media["Now Playing"]
    ipc["msg socket"]
    settings["Settings window<br/>(rivet-shell settings)"]
  end
  compositor["Softcore"]
  portal["xdg-desktop-portal"]

  notes <-->|"JSON lines on stdin and stdout"| plugins
  anyapp -->|"D-Bus: org.freedesktop.Notifications"| notif
  tray -->|"D-Bus: StatusNotifierItem"| trayhost
  menuapp -->|"D-Bus: com.canonical.dbusmenu,<br/>AppMenu.Registrar"| appmenu
  player -->|"MPRIS"| media
  settings -->|"saves, then tells"| ipc
  keys["Compositor key bindings,<br/>plugins' run"] -->|"rivet-shell msg COMMAND"| ipc
  Shell -->|"softcore msg, softcore settings"| compositor
  anyapp -->|"FileChooser"| portal
  portal -->|"backend"| files
  portal -->|"ScreenCast, Screenshot, Settings backend"| compositor
  portal -->|"AppChooser, Access, Print, Notification…<br/>(rivet-shell portal)"| Shell
```

- **Shell plugins.** An app joins the shell through a plugin whose program is the app itself,
  for example `rivet-notes shell-plugin`. The plugin stays running and speaks JSON lines. The
  shell shows what it says (a panel item, a menu, launcher entries under `@notes`) and tells it
  what was chosen, and the app then opens its own window. The API is in
  [PLUGINS.md](../apps/rivet-shell/PLUGINS.md).
- **D-Bus, the standard way:**
  - **Notifications:** the shell serves `org.freedesktop.Notifications`, so any app's
    notifications show.
  - **The tray:** `rivet_xdg::tray` shows a tray icon in any tray.
  - **The App Menu:** apps written with `rivet-menu` export their menus over
    `com.canonical.dbusmenu` to the shell's App Menu item.
  - **Media:** players reach Now Playing through MPRIS.
- **The portal.** Every app opens and saves through xdg-desktop-portal (`rivet_look::chooser`).
  In a Softcore session, the Rivetsoft desktop's included, its backends are Rivetsoft's
  (Softcore's, Rivet Files' and Rivet Shell's), all but the keyring's. [The desktop portal](portal.md) says which answers what.
- **Softcore.** The shell asks `softcore msg` about workspaces and windows, as it asks `niri msg`
  on niri. The shell's Settings draws Softcore's page from `softcore settings describe`, so
  Softcore owns its own settings file.
- **Burrow Bubble.** Apps that sync reach the person's own server over HTTPS through
  `burrow-bubble-client`. No app needs it.

When one of the other programs is missing, the feature that needs it stays out of the way
without an error. An app with no shell, or the shell with none of the apps, still works.

## Anatomy of a Rivetsoft app window

Every Rivetsoft app is built from the same parts. The pictures below are drawn by the crates
themselves (`rivet-build doc-pictures`, from `utilities/gallery`), so they show what the parts look
like today, with each part numbered and the call that draws it. [Components](components.md) shows
each part on its own, in light and dark.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="screenshots/app-anatomy-light.png">
  <img src="screenshots/app-anatomy.png" alt="A Rivetsoft app window, each shared part numbered with the call that draws it">
</picture>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="screenshots/app-anatomy-prefs-light.png">
  <img src="screenshots/app-anatomy-prefs.png" alt="Preferences on its Keyboard and Appearance pages, each part numbered">
</picture>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="screenshots/app-anatomy-states-light.png">
  <img src="screenshots/app-anatomy-states.png" alt="The hamburger with a menu tip, a question that deletes, three answers, a toast with Undo, an empty page and About">
</picture>

The same window in the Retro style: [app-anatomy-retro.png](screenshots/app-anatomy-retro.png),
[light](screenshots/app-anatomy-retro-light.png).

The table names the crate and module behind each part, and which apps still draw it themselves
(December 2026).

| # | Part | Drawn by | Still drawn by the app itself |
|---|---|---|---|
| 1 | **Menu bar** | `rivet_menu::Menus::draw`: the menus are written once, then drawn as the bar, as the hamburger (13), or exported to the panel's App Menu. Right-click menus are `rivet_menu::context`, in the same `menu_style` | |
| 2 | **Toolbar and glyph buttons** | `rivet_look::toolbar`: `panel` (50 tall), `icon_button` with a `glyphs::Glyph`, `menu_button`, `flex_row`, the toolbar `editor` | Files, Bookmarks, Cinema, Recap and Riveting lay out their own toolbar panel |
| 3 | **Search box** | `search::SearchBox`; a location is `toolbar::location_frame` and `crumb` | |
| 4 | **Sidebar rows** | `rivet_look::sidebar`: `frame`, `heading`, `row` (32 high), `empty`; two widths, `NAV_WIDTH` (220) for navigation and `TREE_WIDTH` (260) for trees and two-line rows | Contacts, FTP and Mail use `sidebar::row` so far |
| 5 | **Sortable header** | `list::header` with `list::Column` and `list::Sort` | |
| 6 | **List rows** | `list::Row`: the tint-and-border selection of `theme::paint_selected`, stripes, `.tree(depth, open)` for disclosure; `list::paint` for an app that draws its own rows | Edit's and Notes' own rows, and Files' views |
| 7 | **Status bar with Undo** | `rivet_look::status`: `bar`, `panel`, a line each for work and problems, with a fix button; `Lines` keeps them and takes finished ones down on time. Burrow Bubble's `sync_status` sits at its end | Calendar, Notes, Snip and Manager |
| 8 | **Preferences sidebar** | `rivet_look::prefs::show`: pages the window's full height, groups, search from seven pages | |
| 9 | **Page title** | `prefs::Tab::about`: the page's title and one-line subtitle | |
| 10 | **Keyboard page** | `prefs::card` with `prefs::keys` | Manager has no Keyboard page |
| 11 | **In-app window** | `rivet_look::windows::show_bare` / `show`: drag, resize, Esc closes | |
| 12 | **Appearance page and cards** | `prefs::appearance`; cards are `prefs::card` and `prefs::grid` | Files keeps its own Appearance page, on `prefs::card` |
| 13 | **Hamburger and menu tips** | `rivet_menu::hamburger`, from the same menus; `Menus::item_tip` for a row with a line of explanation | |
| 14 | **A question that deletes** | `dialog::confirm` with `Question::danger`: an outlined danger button and Keep It | |
| 15 | **Three answers** | `dialog::choose`: Save, Don't Save in red, Cancel | |
| 16 | **Toast with Undo** | `status::toast` (`Lines::toast`) for an app with no status bar | |
| 17 | **Empty page** | `empty::page(icon, title, line, action)` | |
| 18 | **About** | `prefs::about` | |
| | **Under all of it** | `rivet_look::live`, `palette`, `theme`: the desktop's colors, light or dark, the accent, corner radii. `fonts`, `icons`, `builtin_icons`. `rivet_xdg::settings`: the settings file. `rivet_kit::app::run`: the window and `--screenshot` | |

Inside the content, an app shares a few more things:
- **Lists:** rows, selection, empty states (`sidebar::empty` in a pane, `empty::page` for a
  whole page). See "Lists and small controls" below.
- **Asking and telling:** dialogs (`rivet_look::dialog`), toasts with Undo
  (`status::Lines`, `status::toast`), progress (`widgets::progress_bar`, `widgets::spinner`).
- **Moving between things:** tabs (`rivet_look::tabs`), the quick panel (`rivet_look::quick`),
  right-click menus.
- **Bringing things in:** drops (`rivet_kit::wldrop`), the file picker (`rivet_look::chooser`).

What each app keeps for itself is its content: Files' views, Edit's editor, Calendar's grid,
Mail's reading pane, Cinema's video.

### Toolbar, symbols, the Retro box and text on a fill

An app must use these instead of drawing its own:
- **The toolbar:** `toolbar::panel(id, fill).show(ui, …)` is the bar along the top, always
  `toolbar::HEIGHT` (50) tall. Its buttons are `toolbar::icon_button` and
  `icon_menu_button` at `toolbar::BUTTON` (34×32), with the three-bar `toolbar::menu_button`
  at the right end. Any app with a row of buttons above its content uses it, the media apps
  included.
- **Symbols:** `rivet_look::glyphs` is Rivetsoft's one painted set (play, pause, next, previous,
  close, find, zoom, turn, open, save, back, forward, record, more and the rest of
  `Glyph::ALL`), with one line weight from the theme (`glyphs::weight`, heavier in Retro).
  Pass a `Glyph` straight to `icon_button`, or draw one with `glyphs::paint` or `show`.
  Use it wherever an app would paint its own symbol or fall back to an emoji or a unicode
  arrow; icons from the icon theme stay for files, folders and apps.
- **The Retro box:** `ink::retro_frame(frame, visuals)` gives a card, bar or popover Retro's
  corner, ink line and hard shadow, keeping its fill and margins; `ink::framed` does it only
  when the window is Retro. Never write the 1.5 line and the 4,4 shadow out by hand.
- **Text on a fill:** `theme::on(fill)` is the color for text and symbols on an accent
  button, a badge or an event: white, then ink, then black, whichever reads at 4.5 to 1. Measure
  any other pair with `theme::contrast`.

### Lists and small controls

A list of things a person picks from (files, messages, people, tracks, a tree of folders) is
drawn with `rivet_look::list`, never with its own selected color, hover or row height:

- `list::row` (28 high) and `list::two_line` (52 high) for the plain cases, and `list::Row` for
  the rest: a lead (`Lead::Icon`, `Symbol`, `Avatar`, `Swatch`), a detail at the right, bold
  for unread, stripes (`.stripe(i)`) and a tree's indent and triangle (`.tree(depth, open)`).
- `list::paint` for a list that lays out its own rows (Files' views, with rubber-band
  selection): it paints the selected tile, the hover or the stripe and gives the text colors.
- `list::header` with `Column` and `Sort` for sortable column headings, and `list::disclosure`
  (or `paint_disclosure`) for anything that folds open.
- Selection is always the tint with a 1px accent edge (`theme::paint_selected`), never a
  solid accent fill. Hover is `list::hover_fill`. A choice of a few (`widgets::segmented`) and
  a menu's chosen option (`Menus::radio`, a dot) follow the same rule. Files' path bar keeps a
  solid accent on the folder you're in: it says where you are, not what's chosen.

Side panels use `sidebar::row`, 32 high, in a panel `sidebar::NAV_WIDTH` (220) wide for
navigation or `sidebar::TREE_WIDTH` (260) for trees and two-line rows.

The small controls in `rivet_look::widgets` replace each app's own copy:

| Need | Use |
|---|---|
| Progress | `progress_bar(ui, frac, h, label)`; a sound meter is `level(ui, level, peak, label)` |
| Waiting | `spinner` (14, inline) or `page_spinner` (28, a page); `paint_spinner` where the app draws its own frame. Never `egui::Spinner` directly |
| One of a few views | `segmented(ui, &mut value, &[(value, "Label")])` |
| A person | `avatar`, `paint_avatar`, `initials`, `avatar_color` |
| A colored check box | `checkbox(ui, &mut on, color, label)`, `paint_check` |
| Buttons and labels | `primary_button`, `danger_button`, `symbol_button`, `tag`, `switch` |
| Text cut to fit | `one_line(painter, text, font, color, max)` |
| A font family | `font_picker` |

## What every app is expected to share

| Part | Comes from | Status |
|---|---|---|
| Colors, light or dark, accent, style (Modern or Retro), text size | `rivet_look::live`, `prefs::appearance` | Shared; every app's Appearance page is `prefs::appearance` but Files', which has its own on `prefs::card` |
| Window start and `--screenshot` | `rivet_kit::app::run`, `rivet_kit::headless` | Shared |
| Settings file | `rivet_xdg::settings` | Shared |
| Toolbar, tabs, search, status bar | `rivet_look::{toolbar, tabs, search, status}` | Search shared; Files, Bookmarks, Cinema, Recap and Riveting still lay out their own toolbar panel |
| Preferences, About, Keyboard | `rivet_look::prefs` (`show`, `card`, `about`, `keys`) | Every app with a window; Manager has no Keyboard page |
| Menus and the App Menu | `rivet_menu` (`Menus`, `hamburger`, `context`, `menu_style`, `bar`) | Every app with a window, right-click menus included |
| File picker | `rivet_look::chooser` | Nearly everywhere |
| Copy and paste, right-click on text | `rivet_look::clip` | Shared |
| Crash notes | `rivet_xdg::crash::install` in `main`, `rivet_look::crash::show_unseen` each frame | Every app with a window but Greeter |
| Drops in | `rivet_kit::wldrop::{start_for, show}` | Every app that takes dropped files |
| Single instance | `rivet_xdg::instance::{claim, Inbox::serve}` | Mail, Calendar, Contacts, Edit, Terminal and Riveting; not Notes yet, and Recap keeps its own socket |
| Notifications | `rivet_xdg::notify` (`notify`, `ask`, or `Note` for replacing and buttons) | Manager calls D-Bus itself |
| Sizes and home paths | `rivet_xdg::text::{human_size, tidy_path, expand_home}` | Shared |
| Burrow Bubble status | `burrow_bubble_client::ui::{sync_status, page}` | Every app that syncs; Terminal shows only the page |
| Words | the `rivet-copy` skill, checked by `rivet-dev check-app` | Checked for every app |

When an app must use the plumbing:
- **Crash notes:** every app with a window. `rivet_xdg::crash::install(CRASH)` first in `main`
  and `rivet_look::crash::show_unseen(ctx, &CRASH)` once a frame; it shows the newest unseen
  report once and never in screenshot runs.
- **Drops:** every app that takes a file dragged onto it. `wldrop::start_for(frame, ctx)` once,
  then `wldrop::show(ctx, area, "Drop to …", hint)` each frame, which returns the dropped files
  from X11 and Wayland alike and draws the one drop highlight. Never read `dropped_files` or
  `hovered_files` directly, and never paint a drop overlay of your own.
- **Single instance:** every app opened from a link, a file or the panel while its window may
  already be open. `instance::claim(name, &Message::from_args(args))` before the window opens:
  `Handed` exits, `First(inbox)` serves the inbox once the window is up. Apps that pass more
  than arguments add fields of their own to the `Message`.
- **Notifications:** anything said outside the window goes through `rivet_xdg::notify`; a
  notification that updates itself uses `Note::replaces` with the id `send` returned.
- **Sizes and paths:** a size in bytes is `text::human_size`, a path shown to a person is
  `text::tidy_path`, and a path typed with `~` is `text::expand_home`.

## Target state

This is the target after the standardization waves (December 2026). Each item names where the
shared piece lives. When a wave lands, its line gets ticked here, so this list always says what
is true.

**Look.** The first nine items are for every app with a window:
- [ ] **Rows:** one selected-row style and one hover, through `rivet_look::sidebar::row` and
  `rivet_look::list` (rows, two-line rows, sortable headers, disclosure). Row heights: 28 in
  lists, 32 in sidebars, 52 for two-line rows. Still open: Files', Edit's, Notes' and the
  players' own rows.
- [x] **Sidebars:** two widths, one for navigation and one for trees and two-line rows. Files
  and Mail start at one and let the person drag it.
- [ ] **Toolbar:** one height, from `rivet_look::toolbar`, with painted icons from
  `rivet_look::glyphs`. Still open: Files, Bookmarks, Cinema, Recap and Riveting lay out their
  own toolbar panel.
- [ ] **Empty states:** `sidebar::empty` inside panes, and `empty::page(icon, title, line,
  action)` for a whole page with nothing in it: title 18 pt, 30% from the top, at most one
  button. An app with an empty page of its own uses it.
- [x] **Dialogs:** `rivet_look::dialog`: `confirm` (yes or no), `confirm_with` (more under
  the line) and `ask` (a line of text), each from a `Question` with buttons named for the
  action. `Question::danger` shows an outlined danger button and "Keep It", and Return never
  confirms it; Esc keeps. `choose` asks with three answers (Save, Don't Save in red, Cancel;
  Esc keeps), `info` shows a sheet with one Close button (Return and Esc close it), and
  `ask_secret` asks for a password. Every question with one action and one way out uses it in
  place of its own `egui::Modal`; `dialog::modal` is a bigger dialog an app lays out itself,
  in `dialog::frame`.
- [ ] **Toasts and Undo:** `rivet_look::status`. An app keeps its notes in `status::Lines`
  (`Line::done`, `Line::undo`, `Line::problem`, `Line::working`), which sets one set of
  timings: a done line goes after 6 s, one with Undo after 10 s, a problem stays until it's
  fixed or dismissed. `Lines::panel` shows them in a status bar, `Lines::bar` in a bar the app
  lays out itself, and `Lines::toast` floats them over the bottom of the window for an app with
  none (`toast_at` puts them elsewhere, as Cinema does above its controls). A line replaces the
  one about the same `who` and `slot`, so two lines about one account stay up side by side
  (Mail's Undo Send). `Lines::post` says a line from code with no `egui::Context`. Undo is the
  line's fix button. Still open: Calendar, Notes, Snip and Manager.
- [x] **Search:** `search::SearchBox` for every search and filter field.
- [ ] **Progress:** one progress bar and one spinner size, from `rivet_look::widgets`. Still
  open: Files' operations bar is egui's.
- [x] **Accent:** every app follows the person's accent and the desktop's colors; none picks
  its own.
- [x] **Shell Settings:** drawn with `rivet_look::prefs`, so it and every app's Preferences
  share one sidebar, card, switch and search.

**Behavior.** For every app:
- [x] **Settings:** `rivet_xdg::settings`, so no app loses a key a newer version wrote.
- [ ] **Preferences:** a Preferences window with Appearance, Keyboard and About pages. Still
  open: Manager has no Keyboard page.
- [x] **Menus:** written once in `rivet_menu`, so they show in the panel's App Menu. The bar
  (`Menus::draw`), the hamburger (`rivet_menu::hamburger`) and every right-click menu
  (`rivet_menu::context`) draw from it in `rivet_menu::menu_style`; no app keeps a menu style or
  an `egui::Response::context_menu` of its own. Where they go is `AppMenu::placement`, from the
  `show_menubar` key read with `rivet_menu::bar::shown`: the bar is on by default only in Files,
  Edit, Notes, FTP and Mail. Greeter, a login screen, has no menu.
- [x] **Crash notes:** installed, and the notice shown once after a crash. Greeter's waits
  for its first release.
- [x] **Drops:** files come in through `rivet_kit::wldrop::show`, so drops work on Wayland and
  every app shows the same drop highlight.
- [ ] **Single instance:** apps opened from links or the panel (Mail, Calendar, Contacts,
  Notes, Edit) hand the request to the window already open, through `rivet_xdg::instance`.
  Still open: Notes.
- [x] **Small helpers:** `rivet_xdg::text::{human_size, tidy_path}`, avatars and the on-color are
  written once.
- [x] **Screenshots:** every app's README picture is drawn in the person's chosen palette, so
  the pictures look like one product: the scripts in `utilities/lib` make the Rivet scheme the
  chosen palette (`shot-palette.sh`), in its light version for a light picture. The desktop's own
  pictures (Rivet Shell, Softcore, Greeter) show the colors matugen makes from the wallpaper.

**Staying each app's own:**
- **Content:** Files' file views (until a `FileSource` lets FTP and Vice share them), Edit's
  editor, Terminal's terminal, Notes' live Markdown, Calendar's grids, Mail's reading pane,
  Riveting's chat, Cinema's video, Snip's canvas, Color's loupe.
- **The desktop's surfaces:** the shell's panel and popups, and Softcore's title bars. They take
  the shared colors, glyphs and contrast, and keep their own layout.

### How the target is kept: `check-app`

`utilities/rivet-dev check-app` enforces the target state. It reads an app's code and lists every
place that draws its own version of a shared piece, with the shared API to use instead. CI runs
it for every app on every push.

- An app on its report-only list (`REPORT_ONLY` in `utilities/lib/check-app.py`) only shows
  its findings. Since the last wave only Softcore and Greeter are on it, each with the reason
  beside it.
- Any other app fails on its first finding. A new app starts clean and stays clean.

| Rule | Finds | Use instead |
|---|---|---|
| `own-color`, `own-radius`, `own-font` | a color, corner radius or font made in the app | `ui.visuals()`, `theme::status`, `theme::r_*`, `fonts::ui_font` |
| `own-accent` | an accent written into the code (a settings file's default is fine) | `live::Appearance`, shown with `prefs::appearance` |
| `own-on-color` | text color on a fill worked out by the app (`StatusColors::on`, `ink::on`, its own) | `theme::on` |
| `own-dialog` | an `egui::Modal` of the app's own | `dialog::confirm`, `choose`, `info`, `ask`, `ask_secret`, `dialog::modal` |
| `own-search` | a text field hinted "Search…", "Find…" or "Filter…" | `search::SearchBox` |
| `own-spinner` | egui's spinner | `widgets::spinner`, `widgets::page_spinner` |
| `own-glyphs` | an icon set painted by the app (`enum Glyph`, `fn …glyph(…)`) | `rivet_look::glyphs`, `toolbar::icon_button(ui, Glyph::…)` |
| `own-retro-box` | Retro's 4,4 hard shadow made by hand | `ink::retro_frame`, `ink::framed` |
| `own-context-menu` | egui's `context_menu` | `rivet_menu::context` |
| `own-menu-style` | a menu style of the app's own, or `Menus::draw_styled` | `rivet_menu::menu_style`, `Menus::draw`, `rivet_menu::hamburger` |
| `prefs`, `menus`, `no-menu` | Preferences or menus not drawn by the crates, or no menu | `prefs::show`, `rivet_menu::Menus` |
| `own-drop` | dropped files read from egui (`dropped_files`, `hovered_files`) | `rivet_kit::wldrop::show` |
| `own-settings` | a settings file parsed by hand (`split_once('=')` in settings.rs, store.rs or config.rs) | `rivet_xdg::settings::Settings` |
| `own-helper` | `human_size`, a `~/` path or `fuzzy_score` written again | `rivet_xdg::text`, `quick::fuzzy_score` |
| `crash` | no `crash::install`, or reports kept but never shown | `rivet_xdg::crash::install`, `rivet_look::crash::show_unseen` |
| `copy`, `long` | words against the `rivet-copy` skill, or past their length | one short sentence; the rest in `docs/guide-backlog.md` |

A line that must stay as it is gets `// check-app: allow` and a comment saying why. For
example, Color's loupe draws its own letters before egui exists. The rules are patterns, not a
compiler: they catch the usual ways an app drifts, and a clean result is not a review. The
tests for the rules are `utilities/lib/check-app-test.py`, which CI runs before the check.
