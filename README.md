<p>
  <img src="apps/rivet-shell/data/rivet-shell.svg" width="88" alt="Rivet Shell icon">
  &nbsp;
  <img src="apps/rivet-files/data/rivet-files.svg" width="88" alt="Rivet Files icon">
  &nbsp;
  <img src="apps/rivet-ftp/data/rivet-ftp.svg" width="88" alt="Rivet FTP icon">
  &nbsp;
  <img src="apps/rivet-notes/data/rivet-notes.svg" width="88" alt="Rivet Notes icon">
  &nbsp;
  <img src="apps/rivet-edit/data/rivet-edit.svg" width="88" alt="Rivet Edit icon">
  &nbsp;
  <img src="apps/rivet-terminal/data/rivet-terminal.svg" width="88" alt="Rivet Terminal icon">
  &nbsp;
  <img src="apps/rivet-welcome/data/rivet-welcome.svg" width="88" alt="Rivet Welcome icon">
  &nbsp;
  <img src="apps/rivet-snip/data/rivet-snip.svg" width="88" alt="Rivet Snip icon">
  &nbsp;
  <img src="apps/rivet-color/data/rivet-color.svg" width="88" alt="Rivet Color icon">
  &nbsp;
  <img src="apps/rivet-longshot/data/rivet-longshot.svg" width="88" alt="Rivet Long Shot icon">
</p>

# Rivetsoft Apps

[![CI](https://github.com/rivetsoft/apps/actions/workflows/ci.yml/badge.svg)](https://github.com/rivetsoft/apps/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/rivetsoft/apps?label=release)](https://github.com/rivetsoft/apps/releases/latest)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Platform: Linux](https://img.shields.io/badge/platform-Linux-informational)](#the-apps)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20egui-orange)](https://github.com/emilk/egui)
![No GTK or Qt](https://img.shields.io/badge/GTK%20%2F%20Qt-none-success)

An ecosystem of Linux desktop software written in Rust, with no GTK or Qt: a desktop shell, a
set of apps, and a small helper that keeps them all up to date.

The website and the docs are at [rivetsoft.github.io](https://rivetsoft.github.io/).

Every piece works on its own. Rivet Files is a file manager on GNOME, KDE or any other desktop;
Rivet Shell runs alongside whatever apps you already use; nothing needs anything else installed.
Each one is released separately, with its own version and changelog. Put them together, though,
and they behave like one system.

The apps have zero telemetry: nothing about you or how you use them is collected or sent, and
crash reports stay on your computer unless you choose to share one, and the
[privacy page](https://rivetsoft.github.io/docs/privacy/) lists what does go online.

## How they fit together

- **One look.** Every app takes your desktop's colors, fonts and icon theme, light or dark, and
  shares the same menus, toolbars, Preferences and quick panel (Ctrl+P).
- **One set of colors, from your wallpaper.** Rivet Shell runs matugen on the wallpaper you
  pick, and every Rivet app follows those colors live, with no restart.
- **One file picker.** Rivet Files can be the Open and Save window for every app, so your
  sidebar, bookmarks and views are the same everywhere.
- **Shared pieces.** Rivet Terminal uses Rivet Edit's color themes; Rivet Edit colors code the
  way Rivet Files' Peek does; Rivet FTP's saved connections also work from plain `ssh`.
- **A dock that knows them.** Rivet Shell's dock starts out with Files, Terminal, Edit and
  Notes pinned.
- **Kept current in one place.** Rivet Welcome installs and updates every app, and its tray
  icon sits in Rivet Shell's panel (or any other tray).

## Rivet Shell: the desktop

### <img src="apps/rivet-shell/data/rivet-shell.svg" width="32" alt=""> Rivet Shell

A desktop shell for Wayland compositors with the layer-shell protocol (niri, Hyprland, Sway and
others): a panel, a dock, an app launcher, quick settings, notifications, desktop widgets and the
wallpaper, which it gives to matugen so every app's colors follow it. Settings in the Rivet look.
**Alpha:** released as pre-releases ([every version](https://rivetsoft.github.io/releases/?app=shell)).
[More about Rivet Shell](apps/rivet-shell/README.md)

![Rivet Shell: the panel, widgets and dock over a wallpaper](docs/screenshots/shell-wide.jpg)

## The apps

### <img src="apps/rivet-files/data/rivet-files.svg" width="32" alt=""> Rivet Files

A file manager in the same vein as Dolphin, Nemo, Thunar and Caja. Minimal or packed with
panels, your choice: Peek previews, split view, filters, bulk rename, Quick Open, and it can be
your other apps' file picker.
**Stable:** released, with AppImage, archive, Flatpak and AUR packaging.
[More about Rivet Files](apps/rivet-files/README.md)

![Rivet Files showing a home folder](docs/screenshots/icons-wide.png)

### <img src="apps/rivet-ftp/data/rivet-ftp.svg" width="32" alt=""> Rivet FTP

A dual-pane file-transfer client: this computer on one side, the server on the other, and a
transfer queue. Saved connections in groups, tabs, editing server files in place, SSH keys, and
saved connections that also work from the command line and plain `ssh`.
**Alpha:** released as pre-releases ([every version](https://rivetsoft.github.io/releases/?app=ftp)). SFTP works; FTP and FTPS
aren't built yet.
[More about Rivet FTP](apps/rivet-ftp/README.md)

![Rivet FTP connected to a server, with finished transfers](docs/screenshots/ftp-connected-wide.png)

### <img src="apps/rivet-notes/data/rivet-notes.svg" width="32" alt=""> Rivet Notes

Markdown notes in plain folders. Live editing, properties from the frontmatter, links between
notes with backlinks, folders and tags, a slash menu, and modules for daily notes and super
todos with a list or board.
**Released** ([every version](https://rivetsoft.github.io/releases/?app=notes)).
[More about Rivet Notes](apps/rivet-notes/README.md)

![Rivet Notes in live mode, with Peek open](docs/screenshots/notes-live-wide.png)

### <img src="apps/rivet-edit/data/rivet-edit.svg" width="32" alt=""> Rivet Edit

A lightweight code editor: open a folder or single files, tree-sitter colors for a dozen
languages, Go to File (Ctrl+P) and Commands (Shift+Ctrl+P) on the same quick panel as the other
apps.
**Released** ([every version](https://rivetsoft.github.io/releases/?app=edit)).
[More about Rivet Edit](apps/rivet-edit/README.md)

![Rivet Edit with a Rust project open](docs/screenshots/edit-editor-wide.png)

### <img src="apps/rivet-terminal/data/rivet-terminal.svg" width="32" alt=""> Rivet Terminal

A terminal with tabs and split panes in layouts (Tall, Fat, Grid, Side by Side, Stacked), in
your desktop's colors or any of Rivet Edit's color themes. Its keys use Ctrl+Shift, so plain
Ctrl+letters reach your programs.
**Released** ([every version](https://rivetsoft.github.io/releases/?app=terminal)).
[More about Rivet Terminal](apps/rivet-terminal/README.md)

![Rivet Terminal with three panes](docs/screenshots/rivet-terminal-wide.png)

### <img src="apps/rivet-snip/data/rivet-snip.svg" width="32" alt=""> Rivet Snip

Clips and marks up screenshots: crop, arrows, boxes, text, numbered steps, a highlighter and
blur, then copy or save. A compositor that takes its own screenshots hands it the picture;
anywhere else `rivet-snip capture` takes one first.
**Alpha:** released as pre-releases ([every version](https://rivetsoft.github.io/releases/?app=snip)).
[More about Rivet Snip](apps/rivet-snip/README.md)

![Rivet Snip with a marked-up screenshot](docs/screenshots/rivet-snip-wide.png)

### <img src="apps/rivet-color/data/rivet-color.svg" width="32" alt=""> Rivet Color

A color picker: pick a color from anywhere on the screen with a loupe over the held-still
screen, and it's copied in hex, RGB, HSL or OKLCH. Its shades, harmonies and contrast, a
history, and palettes kept as GIMP palette files. In Rivet Shell, the panel shows the last
color and `@color` in the launcher copies one.
**Alpha:** released as pre-releases ([every version](https://rivetsoft.github.io/releases/?app=color)).
[More about Rivet Color](apps/rivet-color/README.md)

![Rivet Color with a picked color, its shades and harmonies](docs/screenshots/rivet-color-wide.png)

### <img src="apps/rivet-vice/data/rivet-vice.svg" width="32" alt=""> Rivet Vice

An archive manager: open an archive and walk through it folder by folder, take out all of it or
some, and make new ones as zip, tar.gz, tar.xz, tar.zst or 7z. Rivet Files opens an archive in it
from the right-click menu.
**Alpha:** released as pre-releases ([every version](https://rivetsoft.github.io/releases/?app=vice)).
[More about Rivet Vice](apps/rivet-vice/README.md)

![Rivet Vice inside a trip archive, with folders of photos, maps and notes](docs/screenshots/rivet-vice-wide.png)

### <img src="apps/rivet-calendar/data/rivet-calendar.svg" width="32" alt=""> Rivet Calendar

A calendar kept in plain `.ics` folders that vdirsyncer and khal share: month, week, day and
list views, repeating events, CalDAV, Google and Microsoft accounts, and feeds to subscribe to.
In Rivet Shell, the panel's calendar shows its events.
**Alpha:** released as pre-releases ([every version](https://rivetsoft.github.io/releases/?app=calendar)).
[More about Rivet Calendar](apps/rivet-calendar/README.md)

![Rivet Calendar's month view, with four calendars](docs/screenshots/rivet-calendar-wide.png)

### <img src="apps/rivet-fetch/data/rivet-fetch.svg" width="32" alt=""> Rivet Fetch

`rivetfetch`: this computer at a glance in the terminal, beside Rivet the mascot, in the
desktop's accent. Choose what it shows and in what order.
**Alpha:** released as pre-releases ([every version](https://rivetsoft.github.io/releases/?app=fetch)).
[More about Rivet Fetch](apps/rivet-fetch/README.md)

![rivetfetch in Rivet Terminal, beside the mascot](docs/screenshots/rivet-fetch-wide.png)

> **About the alphas.** The apps marked Alpha are young: things may still change or break.
> Their releases are marked as pre-releases. Use them on servers and files you have backups of.

## Coming soon

These are written and on the main branch but not released yet: no downloads until each one's
first release. To try one now, build it from source.

### <img src="apps/rivet-longshot/data/rivet-longshot.svg" width="32" alt=""> Rivet Long Shot

A picture viewer that steps through a folder in the order Rivet Files shows it, with zoom,
turning, slideshows and camera details.
[More about Rivet Long Shot](apps/rivet-longshot/README.md)

![Rivet Long Shot with a photo of a lake and its camera details](docs/screenshots/rivet-longshot-wide.png)

### <img src="apps/rivet-reader/data/rivet-reader.svg" width="32" alt=""> Rivet Reader

A reader for PDFs and comics, with page thumbnails, the outline, search and dark pages.
[More about Rivet Reader](apps/rivet-reader/README.md)

![Rivet Reader reading a field guide, with the page thumbnails beside it](docs/screenshots/rivet-reader-wide.png)

### <img src="apps/rivet-cinema/data/rivet-cinema.svg" width="32" alt=""> Rivet Cinema

A video and music player with a queue, a frame from anywhere on the seek bar, subtitles, and
each file started where you left it.
[More about Rivet Cinema](apps/rivet-cinema/README.md)

![Rivet Cinema showing a video with its controls and the seek bar](docs/screenshots/rivet-cinema-wide.png)

### <img src="apps/rivet-greeter/data/rivet-greeter.svg" width="32" alt=""> Rivet Greeter

A login screen for greetd that looks like Rivet Shell's lock screen, over the wallpaper and in
the colors each person chose last.
[More about Rivet Greeter](apps/rivet-greeter/README.md)

![Rivet Greeter: the time, who's signing in and the password field over a wallpaper](docs/screenshots/rivet-greeter-wide.png)

### <img src="apps/rivet-mail/data/rivet-mail.svg" width="32" alt=""> Rivet Mail

A mail client for Google, Microsoft and IMAP accounts, read as conversations and kept on this
computer to read offline, with pictures from the internet held back until you ask.
[More about Rivet Mail](apps/rivet-mail/README.md)

![Rivet Mail with a conversation open](docs/screenshots/rivet-mail-wide.png)

### <img src="apps/rivet-bookmarks/data/rivet-bookmarks.svg" width="32" alt=""> Rivet Bookmarks

Bookmarks in groups, and a start page drawn from them for your browser's home page, in your
desktop's colors and over your wallpaper.
[More about Rivet Bookmarks](apps/rivet-bookmarks/README.md)

![Rivet Bookmarks with its groups of links](docs/screenshots/rivet-bookmarks-wide.png)

### <img src="apps/rivetctl/data/rivetctl.svg" width="32" alt=""> rivetctl

Installs, updates and removes the Rivet apps from the terminal, on the same engine as Rivet
Welcome.
[More about rivetctl](apps/rivetctl/README.md)

![rivetctl's list of the Rivet apps in Rivet Terminal](docs/screenshots/rivetctl-wide.png)

## Rivet Welcome: keeping it all current

### <img src="apps/rivet-welcome/data/rivet-welcome.svg" width="32" alt=""> Rivet Welcome

Optional: installs and updates the shell and the apps from their releases, and has a tray icon
that looks for new versions when you sign in and tells you when there are some. Apps installed
some other way (AUR, a distribution package) are shown but left alone.
**Alpha:** released as pre-releases ([every version](https://rivetsoft.github.io/releases/?app=welcome)).
[More about Rivet Welcome](apps/rivet-welcome/README.md)

![Rivet Welcome with two updates and an install under way](docs/screenshots/welcome-wide.png)

## Install

Each app is released on its own, with its own version and changelog, on the
[Releases page](https://github.com/rivetsoft/apps/releases). Rivet Files has an AppImage,
Flatpak and AUR packages; the other released apps come as an archive with an installer. Each
app's README has the steps. On Arch Linux, every released app is also in a signed pacman
repository: see [Rivet on Arch Linux](docs/arch.md).

[Rivet Welcome](apps/rivet-welcome/README.md) can install and update all of them for you. The
apps that aren't released yet are built from source: you need Rust 1.88 or newer, then
`cargo build --release -p rivet-longshot` (or `rivet-reader`, `rivet-cinema`, `rivet-greeter`, `rivet-mail`, `rivet-bookmarks`, `rivetctl`).

## Learn more

- [Documentation](docs/README.md): each app in depth, and the plans
- [Development](docs/development.md): building, checking, releasing, and the repository layout
- Each app's README and changelog, linked from its section above
- [Contributing](CONTRIBUTING.md): how to send a change, and the rules it follows

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

Rivet Edit's file and folder icons are from [Material Design Icons](https://pictogrammers.com/library/mdi/)
by Pictogrammers, under the Apache License 2.0.
Rivet Terminal's terminal emulation is [alacritty_terminal](https://github.com/alacritty/alacritty) (Apache License 2.0).
The wallpaper in Rivet Shell's picture is [Sunset View](https://www.pexels.com/photo/sunset-view-1606327/)
by Vittorio Staffolani, from Pexels.
