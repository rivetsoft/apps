# Rivet

[![CI](https://github.com/rivetsoft/apps/actions/workflows/ci.yml/badge.svg)](https://github.com/rivetsoft/apps/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Built with Rust and egui](https://img.shields.io/badge/built%20with-Rust%20%2B%20egui-orange)](https://github.com/emilk/egui)
![No GTK or Qt](https://img.shields.io/badge/GTK%20%2F%20Qt-none-success)

A whole Linux desktop in Rust and egui: one look, one set of apps and one installer. Run the full
desktop, or add any single app to the one you already have.

Rivet is for people who run Linux and want their desktop and its everyday apps to look and work
alike, without GTK or Qt. Every app is released on its own and works on GNOME, KDE or any other
desktop; together they follow the same colors from your wallpaper, the same fonts and the same
style, Modern or Retro.

The website and the docs are at [rivetsoft.github.io](https://rivetsoft.github.io/).

![The Rivet desktop in the Retro style: Rivet Shell's panel, widgets and dock over a pink dusk, with the launcher showing the Rivet apps](docs/screenshots/readme-desktop-retro.jpg)

<table>
  <tr>
    <td width="50%"><img width="100%" src="docs/screenshots/readme-desktop-modern.jpg" alt="The same desktop in the Modern style, with quick settings open"></td>
    <td width="50%"><img width="100%" src="docs/screenshots/readme-files-retro.png" alt="Rivet Files in the Retro style, showing a home folder"></td>
  </tr>
  <tr>
    <td align="center">Rivet Shell, Modern</td>
    <td align="center">Rivet Files, Retro</td>
  </tr>
  <tr>
    <td width="50%"><img width="100%" src="docs/screenshots/readme-notes-modern.png" alt="Rivet Notes in the Modern style, with a note open in live mode"></td>
    <td width="50%"><img width="100%" src="docs/screenshots/readme-edit-retro.png" alt="Rivet Edit in the Retro style, with a Rust project open"></td>
  </tr>
  <tr>
    <td align="center">Rivet Notes, Modern</td>
    <td align="center">Rivet Edit, Retro</td>
  </tr>
  <tr>
    <td width="50%"><img width="100%" src="docs/screenshots/readme-calendar-retro.png" alt="Rivet Calendar in the Retro style, showing a month"></td>
    <td width="50%"><img width="100%" src="docs/screenshots/readme-files-modern.png" alt="Rivet Files in the Modern style, showing a home folder"></td>
  </tr>
  <tr>
    <td align="center">Rivet Calendar, Retro</td>
    <td align="center">Rivet Files, Modern</td>
  </tr>
</table>

## Install

From the easiest way to the most hands-on:

1. **Rivet Manager.** Download Rivet Manager's AppImage from its
   [latest release](https://rivetsoft.github.io/releases/?app=welcome), make it executable and run it, then install
   the apps you want from its list. They go in `~/.local/bin` and your launcher, with no
   password, and Rivet Manager tells you when there are updates. Steps on the site:
   [Install](https://rivetsoft.github.io/docs/getting-started/install/).
2. **Arch Linux.** Every released app is a package in Rivet's signed pacman repository, updated
   with the rest of your system. Add it as [Rivet on Arch Linux](docs/arch.md) shows, then
   `sudo pacman -Syu rivet-files` (or any other app's package).
3. **An AppImage or the portable archive.** Each app's release has an AppImage you run as it is,
   and an archive with an `install.sh` that installs it for your user. Both are linked against
   glibc 2.31, so Ubuntu 22.04, Debian 12 and newer are fine. Rivet Files' releases also carry a
   Flatpak bundle (not on Flathub yet). Every release is on the [releases page](https://rivetsoft.github.io/releases/).
4. **From source.** With Rust 1.88 or newer, `cargo build --release -p rivet-notes` builds one
   app (`-p rivet-files` for Rivet Files). [Development](docs/development.md) covers the rest.

Releases marked Alpha are pre-releases: early versions that may change, with what's missing
listed in each app's README.

## The apps

Released, each with its own version and changelog:

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | App | What it is | Status | |
| --- | --- | --- | --- | --- |
| <img src="apps/rivet-shell/data/rivet-shell.svg" width="64" alt=""> | Rivet&nbsp;Shell | A Wayland desktop shell: panel, dock, launcher, quick settings, notifications, widgets and wallpaper. Runs on Softcore, or on another layer-shell compositor such as niri, Hyprland or Sway. | Alpha | [README](apps/rivet-shell/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/shell/) |
| <img src="apps/softcore/data/softcore.svg" width="64" alt=""> | Softcore | The Rivet desktop's compositor: windows in columns on a strip you scroll through, workspaces, tabs, an overview and floating windows. | Alpha | [README](apps/softcore/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/softcore/) |
| <img src="apps/rivet-greeter/data/rivet-greeter.svg" width="64" alt=""> | Rivet&nbsp;Greeter | Look good before you log in. A login screen in the wallpaper and colors you chose last. | Alpha | [README](apps/rivet-greeter/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/greeter/) |
| <img src="apps/rivet-files/data/rivet-files.svg" width="64" alt=""> | Rivet&nbsp;Files | The file manager your friends will want. It can also be every app's Open and Save window. | Stable | [README](apps/rivet-files/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/files/) |
| <img src="apps/rivet-notes/data/rivet-notes.svg" width="64" alt=""> | Rivet&nbsp;Notes | Markdown notes in plain folders, with links, properties, daily notes and todos. | Stable | [README](apps/rivet-notes/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/notes/) |
| <img src="apps/rivet-edit/data/rivet-edit.svg" width="64" alt=""> | Rivet&nbsp;Edit | A lightweight code editor for folders and files. | Stable | [README](apps/rivet-edit/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/edit/) |
| <img src="apps/rivet-terminal/data/rivet-terminal.svg" width="64" alt=""> | Rivet&nbsp;Terminal | A terminal with tabs and split panes. | Stable | [README](apps/rivet-terminal/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/terminal/) |
| <img src="apps/rivet-reader/data/rivet-reader.svg" width="64" alt=""> | Rivet&nbsp;Reader | A reader that opens every PDF and comic on the page you left it at. | Stable | [README](apps/rivet-reader/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/reader/) |
| <img src="apps/rivet-ftp/data/rivet-ftp.svg" width="64" alt=""> | Rivet&nbsp;FTP | Dual-pane SFTP with a transfer queue. FTP and FTPS aren't built yet. | Alpha | [README](apps/rivet-ftp/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/ftp/) |
| <img src="apps/rivet-snip/data/rivet-snip.svg" width="64" alt=""> | Rivet&nbsp;Snip | Clips and marks up screenshots. | Alpha | [README](apps/rivet-snip/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/snip/) |
| <img src="apps/rivet-vice/data/rivet-vice.svg" width="64" alt=""> | Rivet&nbsp;Vice | An archive manager: look inside, take out all or some, make new ones. | Alpha | [README](apps/rivet-vice/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/vice/) |
| <img src="apps/rivet-calendar/data/rivet-calendar.svg" width="64" alt=""> | Rivet&nbsp;Calendar | A calendar in plain `.ics` folders, with CalDAV, Google and Microsoft accounts. | Alpha | [README](apps/rivet-calendar/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/calendar/) |
| <img src="apps/rivet-color/data/rivet-color.svg" width="64" alt=""> | Rivet&nbsp;Color | A color picker, with shades, harmonies and palettes. | Alpha | [README](apps/rivet-color/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/color/) |
| <img src="apps/rivet-longshot/data/rivet-longshot.svg" width="64" alt=""> | Rivet&nbsp;Long&nbsp;Shot | Open one picture, then arrow through the whole folder. | Alpha | [README](apps/rivet-longshot/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/longshot/) |
| <img src="apps/rivet-fetch/data/rivet-fetch.svg" width="64" alt=""> | Rivet&nbsp;Fetch | `rivetfetch`: this computer at a glance in the terminal. | Alpha | [README](apps/rivet-fetch/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/fetch/) |
| <img src="apps/rivet-manager/data/rivet-manager.svg" width="64" alt=""> | Rivet&nbsp;Manager | Installs and updates the shell and the apps, with a tray icon. | Alpha | [README](apps/rivet-manager/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/welcome/) |
| <img src="apps/rivetctl/data/rivetctl.svg" width="64" alt=""> | rivetctl | Installs, updates and builds the apps from the terminal, and lets AI assistants do it over MCP. | Stable | [README](apps/rivetctl/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.github.io/rivetctl/) |

### Not released yet

These are on the main branch but have no release and no download. Build one from source to try
it. Rivet Cinema also has nightly builds on Rivet Manager's Edge channel.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | App | What it is | |
| --- | --- | --- | --- |
| <img src="apps/rivet-cinema/data/rivet-cinema.svg" width="64" alt=""> | Rivet&nbsp;Cinema | A video and music player. | [README](apps/rivet-cinema/README.md) |
| <img src="apps/rivet-mail/data/rivet-mail.svg" width="64" alt=""> | Rivet&nbsp;Mail | A mail client for Google, Microsoft and IMAP accounts. Early alpha. | [README](apps/rivet-mail/README.md) |
| <img src="apps/rivet-bookmarks/data/rivet-bookmarks.svg" width="64" alt=""> | Rivet&nbsp;Bookmarks | Bookmarks in groups, and a start page drawn from them for your browser. Early alpha. | [README](apps/rivet-bookmarks/README.md) |
| <img src="apps/rivet-recap/data/rivet-recap.svg" width="64" alt=""> | Rivet&nbsp;Recap | Records meetings on this computer, with notes as they happen. Early alpha. | [Design](docs/recap.md) |
| <img src="apps/riveting/data/riveting.svg" width="64" alt=""> | Riveting | A room and a task board for Rivets, assistants that answer through your own `claude`, `codex`, `grok` or `opencode` command. Early alpha. | [README](apps/riveting/README.md) |

## How they fit together

- **Softcore underneath.** Softcore is the compositor: it puts windows on the screen, runs the
  session and starts Rivet Shell. The shell's panel, dock and launcher know its workspaces and
  windows, and its Settings has a page for Softcore's own settings. In the Retro style Softcore's
  window borders take the apps' ink outline and hard shadow, and it runs the login screen too:
  `softcore --greeter rivet-greeter` shows Rivet Greeter for greetd, with the lock screen's face.
- **One look.** Every app takes your desktop's colors, fonts and icon theme, light or dark, in
  the Modern or Retro style, and shares the same menus, Preferences and quick panel (Ctrl+P).
- **Colors from your wallpaper.** Rivet Shell has matugen make colors from the wallpaper you
  pick, and running Rivet apps follow them with no restart.
- **One file picker.** Rivet Files can be the Open and Save window for every app, so your
  sidebar and bookmarks are the same everywhere.
- **Apps on the panel.** Notes, FTP, Edit, Calendar, Color and Mail add items to Rivet Shell's
  panel and commands to its launcher through plugins.

Every piece still works alone: an app needs no shell, the shell needs none of the apps and runs
on other compositors, and Softcore runs other panels and shells.
The apps collect nothing about you; the [privacy page](https://rivetsoft.github.io/docs/privacy/) lists what goes
online.

## Learn more

- [The website](https://rivetsoft.github.io/) and [the docs](https://rivetsoft.github.io/docs/)
- [Documentation in this repository](docs/README.md): longer write-ups and plans
- [Contributing](CONTRIBUTING.md): how to send a change, and the rules it follows
- [Development](docs/development.md): building, checking and the layout of this repository
- [Making a new app](docs/new-app.md): the generator, the conformance check and the step-by-step, so a new app matches the rest

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

Rivet Edit's file and folder icons are from [Material Design Icons](https://pictogrammers.com/library/mdi/)
by Pictogrammers, under the Apache License 2.0.
Rivet Terminal's terminal emulation is [alacritty_terminal](https://github.com/alacritty/alacritty) (Apache License 2.0).
