<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/rivetsoft-lockup-modern-dark.svg">
    <img src="docs/brand/rivetsoft-lockup-modern-light.svg" width="280" alt="Rivetsoft">
  </picture>
</p>

# Rivetsoft Apps

[![CI](https://github.com/rivetsoft/apps/actions/workflows/ci.yml/badge.svg)](https://github.com/rivetsoft/apps/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

<!-- copy:lead -->
**Use one app, or use them all.** Rivetsoft is a slew of Linux apps and a desktop that look alike, work well together and are each great on their own, all dressed in your wallpaper's colors.
<!-- /copy:lead -->

Run the full desktop, or add any single app to the one you already have.

Rivetsoft is for people who run Linux and want their desktop and its everyday apps to look and work
alike. Every app is released on its own and works on GNOME, KDE or any other
desktop; together they follow the same colors from your wallpaper, the same fonts and the same
style, Modern or Retro.

The website and the docs are at [rivetsoft.org](https://rivetsoft.org/).

What we're building next is on the [roadmap](https://rivetsoft.org/roadmap/), and your ideas go in [Discussions](https://github.com/rivetsoft/apps/discussions/categories/ideas).

![The Rivetsoft desktop in the Retro style: Rivet Shell's panel, widgets and dock over a pink dusk, with the launcher showing Rivetsoft's apps](docs/screenshots/readme-desktop-retro.jpg)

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
  <tr>
    <td width="50%"><img width="100%" src="docs/screenshots/shell-overview.jpg" alt="Rivet Shell's overview, with the clock, the weather, what's playing and the toggles"></td>
    <td width="50%"><img width="100%" src="docs/screenshots/shell-dynamic-icons.png" alt="Rivet Shell's Dynamic icons card, with choices of tile shape and finish"></td>
  </tr>
  <tr>
    <td align="center">Rivet Shell's overview</td>
    <td align="center">Rivet Shell's Dynamic icons</td>
  </tr>
</table>

## Install

From the easiest way to the most hands-on:

1. **Rivet Manager.** Download Rivet Manager's AppImage from its
   [latest release](https://rivetsoft.org/releases/?app=welcome), make it executable and run it, then install
   the apps you want from its list. They go in `~/.local/bin` and your launcher, with no
   password, and Rivet Manager tells you when there are updates. rivet-tui, its terminal twin, also
   installs Softcore and Rivet Shell, which your login screen then lists as Rivetsoft. Steps on the site:
   [Install](https://rivetsoft.org/docs/getting-started/install/).
2. **Arch Linux.** Every released app is a package in Rivetsoft's signed pacman repository, updated
   with the rest of your system. Add it as [Rivetsoft on Arch Linux](docs/arch.md) shows, then
   `sudo pacman -Syu rivet-files` (or any other app's package). `rivet-desktop` is the whole
   desktop, which your login screen lists as Rivetsoft.
3. **An AppImage or the portable archive.** Each app's release has an AppImage you run as it is,
   and an archive with an `install.sh` that installs it for your user. Both are linked against
   glibc 2.31, so Ubuntu 22.04, Debian 12 and newer are fine. Every release is on the [releases page](https://rivetsoft.org/releases/).
4. **From source.** With Rust 1.95 or newer, `cargo build --release -p rivet-notes` builds one
   app (`-p rivet-files` for Rivet Files). [Development](docs/development.md) covers the rest.

Releases marked Alpha are pre-releases: early versions that may change, with what's missing
listed in each app's README.

To try the desktop before installing anything, start
[Rivet Mixtape](https://github.com/rivetsoft/rivet-mixtape), a live ISO with `rivet-desktop` on it,
from a USB stick or a virtual machine.

## The apps

Released, each with its own version and changelog:

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | App | What it is | Status | |
| --- | --- | --- | --- | --- |
| <img src="apps/rivet-shell/data/rivet-shell.svg" width="64" alt=""> | Rivet&nbsp;Shell | **Pick a wallpaper and your entire desktop adapts.** A panel, dock, launcher, widgets and wallpaper for Wayland desktops. | Alpha | [README](apps/rivet-shell/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/shell/) |
| <img src="apps/softcore/data/softcore.svg" width="64" alt=""> | Softcore | **Open way too many windows. Keep scrolling.** A scrolling compositor: windows in columns on a strip you scroll through. | Alpha | [README](apps/softcore/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/softcore/) |
| <img src="apps/rivet-greeter/data/rivet-greeter.svg" width="64" alt=""> | Rivet&nbsp;Greeter | **Look good before you log in.** A login screen in the wallpaper and colors you chose last. | Stable | [README](apps/rivet-greeter/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/greeter/) |
| <img src="apps/rivet-lockbox/data/rivet-lockbox.svg" width="64" alt=""> | Rivet&nbsp;Lockbox | **Keeps your secrets. Unlike your coworkers.** A keyring for passwords and keys, encrypted on disk. | Alpha | [README](apps/rivet-lockbox/README.md) |
| <img src="apps/rivet-files/data/rivet-files.svg" width="64" alt=""> | Rivet&nbsp;Files | **The file manager your friends will want.** | Stable | [README](apps/rivet-files/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/files/) |
| <img src="apps/rivet-notes/data/rivet-notes.svg" width="64" alt=""> | Rivet&nbsp;Notes | **Jot it down before you forget it. Again.** Markdown notes in plain folders, with links, tags and todos. | Stable | [README](apps/rivet-notes/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/notes/) |
| <img src="apps/rivet-edit/data/rivet-edit.svg" width="64" alt=""> | Rivet&nbsp;Edit | **A dope code editor.** A code editor with a file tree, quick open and syntax colors. | Stable | [README](apps/rivet-edit/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/edit/) |
| <img src="apps/rivet-terminal/data/rivet-terminal.svg" width="64" alt=""> | Rivet&nbsp;Terminal | **Panefully easy. Terminally addicting.** A terminal with tabs and split panes, in your desktop's colors. | Stable | [README](apps/rivet-terminal/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/terminal/) |
| <img src="apps/rivet-reader/data/rivet-reader.svg" width="64" alt=""> | Rivet&nbsp;Reader | **Finally read the manual.** Read PDFs and comic books, scrolling or a page at a time. | Stable | [README](apps/rivet-reader/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/reader/) |
| <img src="apps/rivet-ftp/data/rivet-ftp.svg" width="64" alt=""> | Rivet&nbsp;FTP | **Move them files across the web.** Copy files to and from servers over SFTP, FTP and FTPS, side by side. | Alpha | [README](apps/rivet-ftp/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/ftp/) |
| <img src="apps/rivet-snip/data/rivet-snip.svg" width="64" alt=""> | Rivet&nbsp;Snip | **Point a big red arrow at the bug.** Clip and mark up screenshots, and record the screen. | Alpha | [README](apps/rivet-snip/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/snip/) |
| <img src="apps/rivet-vice/data/rivet-vice.svg" width="64" alt=""> | Rivet&nbsp;Vice | **Grab the one file you wanted. Leave the rest zipped.** Open archives, extract from them and make new ones. | Alpha | [README](apps/rivet-vice/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/vice/) |
| <img src="apps/rivet-calendar/data/rivet-calendar.svg" width="64" alt=""> | Rivet&nbsp;Calendar | **See the meetings you want to skip.** Your events by day, week or month, from plain folders or online accounts. | Alpha | [README](apps/rivet-calendar/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/calendar/) |
| <img src="apps/rivet-color/data/rivet-color.svg" width="64" alt=""> | Rivet&nbsp;Color | **Grab that hue.** Pick colors from the screen and keep them in palettes. | Alpha | [README](apps/rivet-color/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/color/) |
| <img src="apps/rivet-longshot/data/rivet-longshot.svg" width="64" alt=""> | Rivet&nbsp;Long&nbsp;Shot | **See your ugly mug.** Look through the pictures in a folder. | Alpha | [README](apps/rivet-longshot/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/longshot/) |
| <img src="apps/rivet-cinema/data/rivet-cinema.svg" width="64" alt=""> | Rivet&nbsp;Cinema | **Watch movies and play music you legally own…** Play videos and music from files and folders. | Alpha | [README](apps/rivet-cinema/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/cinema/) |
| <img src="apps/rivet-fetch/data/rivet-fetch.svg" width="64" alt=""> | Rivet&nbsp;Fetch | **Fetch them deets.** This computer at a glance in the terminal, beside Rivet the mascot. | Alpha | [README](apps/rivet-fetch/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/fetch/) |
| <img src="crates/rivet-icons/data/rivet-icons.svg" width="64" alt=""> | Rivet&nbsp;Icons | **Your icons, but they match.** Your apps on matching icon tiles, in your desktop's colors. | Alpha | [README](crates/rivet-icons/README.md) |
| <img src="crates/rivet-cursor/data/rivet-cursors.svg" width="64" alt=""> | Rivet&nbsp;Cursors | **Get the point. In four styles.** Modern, Retro, Glass and Beige cursor themes for any desktop. | Alpha | [README](crates/rivet-cursor/README.md) |
| <img src="apps/rivet-manager/data/rivet-manager.svg" width="64" alt=""> | Rivet&nbsp;Manager | **Easy app management… with an app!** Install and update Rivetsoft's apps, with a tray icon for what's new. | Alpha | [README](apps/rivet-manager/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/welcome/) |
| <img src="apps/rivet-tui/data/rivet-tui.svg" width="64" alt=""> | Rivet Manager TUI | **Easy app management… without the app.** Rivet Manager in the terminal: install, update and build Rivetsoft's apps. | Stable | [README](apps/rivet-tui/README.md)&nbsp;·&nbsp;[site](https://rivetsoft.org/rivet-tui/) |

### Not released yet

These are on the main branch but have no release and no download. Build one from source to try
it.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | App | What it is | |
| --- | --- | --- | --- |
| <img src="apps/rivet-mail/data/rivet-mail.svg" width="64" alt=""> | Rivet&nbsp;Mail | **Your unread mail, now available offline.** Read and send mail from your accounts, as conversations. | [README](apps/rivet-mail/README.md) |
| <img src="apps/rivet-bookmarks/data/rivet-bookmarks.svg" width="64" alt=""> | Rivet&nbsp;Bookmarks | **Finally use the bookmarks you saved.** Keep your bookmarks in groups, with a start page for your browser. | [README](apps/rivet-bookmarks/README.md) |
| <img src="apps/rivet-recap/data/rivet-recap.svg" width="64" alt=""> | Rivet&nbsp;Recap | **Record the meeting. Pretend you were listening.** Record meetings on this computer and keep notes as they happen. | [Design](docs/recap.md) |
| <img src="apps/rivet-calc/data/rivet-calc.svg" width="64" alt=""> | Rivet&nbsp;Calc | **Do the math. Keep the receipts.** A calculator with scientific and programmer modes and a history. | [README](apps/rivet-calc/README.md) |
| <img src="apps/riveting/data/riveting.svg" width="64" alt=""> | Riveting | **Hire a team. Skip the interviews.** Chat with your Rivets, alone or in rooms, and see the tasks they are doing. | [README](apps/riveting/README.md) |

## How they fit together

- **Softcore underneath.** Softcore is the compositor: it puts windows on the screen, runs the
  session and starts Rivet Shell. The shell's panel, dock and launcher know its workspaces and
  windows, and its Settings has a page for Softcore's own settings. In the Retro style Softcore's
  window borders take the apps' ink outline and hard shadow, and it runs the login screen too:
  `softcore --greeter rivet-greeter` shows Rivet Greeter for greetd, with the lock screen's face.
- **Made the same way.** Every app is written in Rust and egui, with no GTK or Qt, on the same
  shared crates.
- **One look.** Every app takes your desktop's colors, fonts and icon theme, light or dark, in
  the Modern or Retro style, and shares the same menus, Preferences and quick panel (Ctrl+P).
- **Colors from your wallpaper.** Rivet Shell has matugen make colors from the wallpaper you
  pick, and Rivetsoft's apps follow them as they run, with no restart.
- **One file picker.** Rivet Files can be the Open and Save window for every app, so your
  sidebar and bookmarks are the same everywhere.
- **Apps on the panel.** Notes, FTP, Edit, Calendar, Color and Mail add items to Rivet Shell's
  panel and commands to its launcher through plugins.

Every piece still works alone: an app needs no shell, the shell needs none of the apps and runs
on other compositors, and Softcore runs other panels and shells.
The apps collect nothing about you; the [privacy page](https://rivetsoft.org/docs/privacy/) lists what goes
online.

## Learn more

- [The website](https://rivetsoft.org/) and [the docs](https://rivetsoft.org/docs/)
- [Documentation in this repository](docs/README.md): longer write-ups and plans
- [Contributing](CONTRIBUTING.md): how to send a change, and the rules it follows
- [Development](docs/development.md): building, checking and the layout of this repository
- [Making a new app](docs/new-app.md): the generator, the conformance check and the step-by-step, so a new app matches the rest

Follow along: [Discord](https://discord.gg/MJ39vuUZ6u) · [Bluesky](https://bsky.app/profile/rivetsoft.org) · [X](https://x.com/rivetsoft) · [YouTube](https://www.youtube.com/@rivetsoft)

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

Rivet Edit's file and folder icons are from [Material Design Icons](https://pictogrammers.com/library/mdi/)
by Pictogrammers, under the Apache License 2.0.
Rivet Terminal's terminal emulation is [alacritty_terminal](https://github.com/alacritty/alacritty) (Apache License 2.0).
