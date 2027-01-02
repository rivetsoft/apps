# System updates

Rivet Manager and rivet-tui update the Rivet apps. On Rivet Mixtape they also update the system
itself; everywhere else that's another program's job, and they stay out of its way. The engine is
`crates/rivet-install/src/system.rs`, with Manager's System view (`apps/rivet-manager/src/gui/system.rs`)
and `rivet-tui system-update` (`apps/rivet-tui/src/system.rs`) as its two faces.

## Whose job it is

| System | By default | Through |
| --- | --- | --- |
| Rivet Mixtape | Manager is the updater | pacman, or PackageKit when it's installed with its pacman (alpm) backend; then Flatpak |
| Arch and its family, without the Rivet desktop | off | PackageKit with its pacman backend only; then Flatpak |
| Other Linux | off | PackageKit only; then Flatpak |
| Image-based Linux (Silverblue, Bazzite) | off, and can't be turned on | nothing: the image updates as a whole |
| A live session from an Arch ISO | off, and can't be turned on | nothing |
| FreeBSD | off | pkg |

Rivet Mixtape is told by what it is, since its installed system calls itself CachyOS: an Arch-family
system (`ID` or `ID_LIKE` in os-release) whose `/etc/pacman.conf` has the `[rivet]` repository and
which has `rivet-desktop` installed. `rivet-desktop` depends on `rivet-manager`, so a Mixtape has
it. A live session (`/run/archiso`) is never updated: it's gone at the next start, and an update
would only fill its memory.

Where it's off, Settings, Updates names the updater found (GNOME Software, Discover, Pamac, COSMIC
Store, Update Manager, Software Updater, AppCenter, dnfdragora, Yum Extender, Octopi, OctoPkg; the
desktop's own first) with a button that opens it, and a switch, Update the system from Rivet
Manager. The switch is `system_updates=` in Manager's settings file, which rivet-tui reads and
`rivet-tui system-update on` and `off` write. On, the System view appears beside Apps.

## Looking for updates

Looking never asks for a password and never changes the system.

- **pacman.** The package lists are downloaded with `curl` into `~/.cache/rivet-manager/system/pacman/sync`
  from the servers `pacman-conf` gives, beside a link to the installed database, and
  `pacman --dbpath` reads them from there: `-Qu` for the versions, `-Sup --print-format` for the
  whole transaction with each download's size. It's what `checkupdates` does, without needing
  fakeroot. The system's own lists in `/var/lib/pacman/sync` are never refreshed by a look: lists
  newer than the installed packages are the partial upgrade Arch warns about. A repository that
  signs its list (`[rivet]` does) has its signature fetched too, and pacman checks it.
- **PackageKit.** `pkcon refresh`, then `pkcon get-updates`. It gives no sizes.
- **pkg.** `pkg upgrade -n`, or with `-U` (the catalogs last fetched) where this account can't
  fetch them.
- **Flatpak.** `flatpak remote-ls --updates`, on every system that has Flatpak.

What was found is kept in `~/.cache/rivet-manager/system/last-check.json`, so the window, the tray
and rivet-tui show the same thing; an update removes it.

## Updating

One Update covers the packages, then Flatpak's apps.

- **pacman** runs as root as one fixed command and no shell: `pacman -Syu --noconfirm`, by its
  whole path in a system folder, through `pkexec` (the window, the tray's notification) or `sudo`
  (rivet-tui in a terminal). A program in a home folder is never run as root.
- **A keyring first.** When `archlinux-keyring`, `cachyos-keyring`, `rivet-keyring` or another
  `-keyring` package is among the updates, `pacman -Sy --needed --noconfirm -- KEYRINGS` runs
  before the rest, since new packages may be signed with keys only the new keyring has. That is a
  second command, so the password is asked for twice that time. A second password that isn't
  given leaves the keyring in and pacman's lists refreshed with the rest as it was, so it says
  **Only the keyring was updated** with `sudo pacman -Syu` to finish, never that nothing was
  updated.
- **A question pacman would ask** (a conflict, a replacement it won't make by default) stops the
  update with pacman's own last line and `sudo pacman -Syu` to finish it in a terminal.
- **The lock.** `db.lck` with a package manager running (pacman, pamac, yay, paru, PackageKit,
  Octopi, makepkg): "pamac is using the package manager. Try again when it's done." With nothing
  running, the lock was left behind, and the message gives the command that removes it. Manager
  never removes it itself.
- **PackageKit** is `pkcon update`, and asks for the password itself. **pkg** is `pkg upgrade -y`
  as root. **Flatpak** is `flatpak update -y --noninteractive` as the person; it asks itself for
  apps installed for everyone.

Before it starts, the view says when a restart will follow: a kernel among the packages, or the
parts everything runs on (glibc, systemd, D-Bus, Mesa, firmware and microcode, NVIDIA's drivers).
Afterwards it says so again, with Restart Now; a running kernel whose modules the update replaced
counts whatever the names said, and so does Debian's `/run/reboot-required`. When Snapper has a
configuration or Timeshift is set up, a line says there are snapshots to go back to. Settings
files left with a new version beside them (`.pacnew` under `/etc`, newer than the update's start)
are listed to merge. The whole output is kept in `~/.cache/rivet-manager/system/last-update.log`.

## The tray and notifications

The tray looks for system updates when it looks for apps', where they're on. Its icon gets its
dot, its menu gets Update the System…, and a notification (shown by Rivet Shell or any
notification service) says how many there are and how much they download, with an Update button
that opens the window on its System view and starts the update. `rivet-manager --system` opens
that view.

## rivet-tui

```sh
rivet-tui system-update            # list, ask, update
rivet-tui system-update --check    # only list; ends with 2 when there are updates
rivet-tui system-update --check --json
rivet-tui system-update --yes      # don't ask first
rivet-tui system-update on         # turn it on where it's off by default (off: turn it off)
```

## Shell Settings

With Rivet Manager installed, Rivet Shell's Settings has an Updates page for the system updates
switch, the tray, how often it looks and the channel. It writes Manager's settings file one key at
a time, leaving the other lines. Manager's Preferences link there when the installed Shell has
`rivet-shell settings updates`, and keep their own controls otherwise.

## Checks

`crates/rivet-install/src/system/tests.rs` runs the engine against stand-in programs (shell scripts
named pacman, pacman-conf, curl, flatpak, pkcon and pkg) and a folder read as the system.
`RIVET_SYSTEM_ROOT` and `RIVET_SYSTEM_PROGRAMS` do the same for a whole program; with stand-ins
nothing is run as root. `RIVET_MANAGER_VIEW=system` with `RIVET_MANAGER_SYSTEM=mixtape`, `updating`,
`done`, `uptodate`, `locked`, `on` or `freebsd` draws the System view, and
`RIVET_MANAGER_VIEW=settings` with `RIVET_MANAGER_SYSTEM=other` the Settings card.

## Not yet

- PackageKit is spoken to through `pkcon`, so a system with the service but not the command
  (Debian's `packagekit-tools`) can't turn updates on. Its D-Bus interface would lift that and
  give sizes.
- pkg's path is checked against stand-ins only, not on a FreeBSD machine.
