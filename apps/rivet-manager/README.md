# <img src="data/rivet-manager.svg" width="40" alt=""> Rivet Manager

<!-- copy:lead -->
**Easy app management… with an app!** Installs and updates Rivetsoft's apps, checks each download against its published sha256, and tells you from the tray when there's something new. No password needed.
<!-- /copy:lead -->

It's optional: every app can still be installed by hand from its release archive. **Stable**
since 0.6.0: its releases are full releases ([the bar](../../docs/stability.md);
[every version](https://rivetsoft.org/releases/?app=welcome)).

It was called Rivet Welcome before. A Rivet Welcome updates itself into Rivet Manager and
keeps its settings, the versions you kept and the tray; `rivet-welcome` still starts it.

![Rivet Manager with two updates ready](../../docs/screenshots/welcome-wide.png)

- **Every app in one place.** Every released Rivetsoft app and Rivet Manager itself, each
  with what's installed, what's out, and Install, Update, Open or Remove. An app
  released after this version (a tag like `rivet-something-v0.1.0` with a Linux archive) shows
  up too, so nothing waits for Rivet Manager to learn its name.
- **System updates on Rivet Mixtape.** There Rivet Manager is the system updater: its System
  view lists what would change and how much it downloads, and one Update Now covers Arch's,
  CachyOS's and Rivetsoft's packages and Flatpak apps, with a restart asked for when the kernel
  changes. On other systems it names the updater you already have and leaves the job to it,
  unless you turn Manager's own on in Settings, Updates (through PackageKit, or pkg on FreeBSD).
  [How it works](../../docs/system-updates.md).
- **Utilities, together.** Rivet Icons, Rivet Cursors and Rivet Fetch have their own section
  below the apps.
- **Installs the way the archives do.** It downloads the release archive for this computer,
  checks it against the `.sha256` published with it, and runs the `install.sh` inside: the
  program goes in `~/.local/bin` and the app in your launcher. No password. Removing takes the
  program and its launcher entry and icon; settings and documents stay.
- **The desktop comes another way.** Softcore and Rivet Shell aren't offered as new installs:
  the Rivetsoft desktop comes from its packages ([rivet] on Arch, Fedora COPR, OBS) or Rivet
  Mixtape, and `rivet-tui install softcore rivet-shell` still installs them for your user. A
  Softcore or Rivet Shell that Rivet Manager installed before stays listed under Desktop, where
  it keeps updating and can be removed; removing Softcore takes its login screen entry away too
  (the one step that asks for your password, pkexec), unless a Softcore installed for everyone
  is still there for it to start.
- **Stable, alpha or edge.** Settings → Versions decides what's offered. Stable: an app's
  stable releases, or its alpha versions while it has no stable release yet. Alpha: every
  release, alpha versions included. Edge: a build of each app's newest code from `main`, made
  every night, shown by its commit and day (`edge build abc1234 from 2026-11-27`); an app with
  no edge build gets its newest release. Going back from Edge replaces the edge builds with
  the channel's releases, though their numbers are lower.
- **Leaves other installs alone.** An app installed by Flatpak, a package (AUR, a
  distribution) or a build in `/usr/local/bin` is shown with its version and where it came
  from, but not updated or removed here.
- **A tray icon.** It starts when you sign in and looks for releases straight away, then every
  few hours (Settings: every 3, 6 or 12 hours, daily, or only at sign-in). When there are
  updates it shows a dot and sends a notification once. Click it to open the window; its menu
  has Check for Updates and Install Updates. It works with any tray that speaks
  StatusNotifierItem: Rivet Shell, KDE, waybar and others. Turn it off in Settings.
- **Online Accounts.** Settings → Online Accounts lists the accounts every Rivetsoft app shares, which apps use
  each one, and adds or removes one for all of them at once
  ([docs/accounts.md](../../docs/accounts.md)).

![Rivet Manager's installed apps, with the Utilities section below them: Rivet Fetch, Rivet Icons and Rivet Cursors](../../docs/screenshots/welcome-utilities-wide.png)

![Rivet Manager's Settings on the Updates page: the tray, notifications, which versions to install and how often to look](../../docs/screenshots/welcome-settings-wide.png)

## Building from source

Any app in Rivet Manager's list can be built on your computer instead of downloaded. Choose
**Build from Source…** in a card's "…" menu, or turn on **Build apps from source** under
Settings → Updates to build them all; a card's **Download Instead** turns it back off for that
one.

Before a build, Rivet Manager lists what it needs (git, Rust, a C compiler and the app's system
libraries) with the command that installs anything missing. The build runs the same installer
as `rivet-tui build`, at the release's tag (an Edge build at its commit), and shows cargo's
progress and output with a button to cancel. It compiles half as many crates at once as there
are processors (`CARGO_BUILD_JOBS` overrides that) at a low priority. A canceled or failed
build leaves the installed version in place, and the next one reuses what was compiled. One
build runs at a time; others wait. Updates, including the tray's Install Updates, build from
the new release.

What was compiled stays in the cache folder for the next build, and can take a few gigabytes.
The Building card in Settings shows how much room it takes, with a button that removes it.
Rivet Manager removes it by itself once no app is set to build from source.

## Burrow Bubble

The Burrow Bubble page is the one place to see and change how this computer syncs with a
[Burrow Bubble](https://github.com/rivetsoft/burrow-bubble) server. It pairs this computer (the same pairing every
app shares), changes the server's address when it moves, and forgets it. Once paired, it says
whether the server answers and who you're signed in as, and lists each installed app that
syncs (Rivet Bookmarks, Calendar, Notes, Edit and Terminal) with its switches, when it last
synced, and which of its things AI can read. The switches are the same ones each app shows, kept
by `burrow-bubble-client`, so a change in either place shows in the other, and an app that's open
takes it at its next sync. On a computer that isn't paired, the page shows pairing alone.

## Doctor

The Doctor page shows, for each installed app, the programs and libraries it uses when they're
there and what each one adds: ffmpeg for video previews in Rivet Files, grim for Rivet Snip's own
screenshots, libmpv for Rivet Cinema, matugen for Rivet Shell's colors from the wallpaper, a
keyring for the passwords Rivet FTP, Calendar and Mail remember, and the rest. A missing piece is
normal: the app works without it and leaves that one thing out.

Each missing piece comes with the command that installs it on this system, with a Copy button.
The system is read from `/etc/os-release`: `dnf` on Fedora and its relatives, `rpm-ostree` on
Silverblue and Kinoite, `apt` on Debian, Ubuntu and theirs, `pacman` on Arch and theirs, and
`zypper` on openSUSE. Rivet Manager never runs the command, since it asks for your password. When
a piece isn't packaged for your system (matugen on Debian, for one), the page says so instead of
guessing a name.

It checks the computer as a whole too: that `~/.local/bin` is on PATH, that Softcore is on the
login screen when it's installed (Add to Login Screen puts it back), that Rivet Files still
answers as the Open and Save window when it was made one (Set Up Again), and that something
shows tray icons while the tray is on. Rivet Reader's PDFium comes back with Install Again.
Only installed apps are listed. The checks run in the background and Check Again runs them
again. `rivet-tui doctor` prints the same report in a terminal.

![Rivet Manager's Doctor page: everything the installed apps use is here](../../docs/screenshots/welcome-doctor-wide.png)

## From a terminal

```sh
rivet-manager                # the window (and the tray, when it's on)
rivet-manager --tray         # only the tray
rivet-manager list           # every app: installed and released versions
rivet-manager check          # look for updates (exit status 2 when there are some)
rivet-manager install notes edit
rivet-manager update         # install every update
rivet-manager remove ftp
```

It needs `curl`, `tar` and `sha256sum`, which nearly every Linux system has. Building from source
also needs git, Rust, a C compiler and the app's system libraries.

## AI tools

AI assistants can use Rivet Manager to see which of Rivetsoft's apps and plugins you have, install,
update and remove them, turn plugins on or off, keep an app at a version, and check what your apps
are missing. The command is `rivet-manager mcp`, a tool server that speaks MCP over standard input
and output. With Ask first on, which is the default, your AI app asks you before a change. Removing
something always asks.

`rivet-manager mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Settings has a switch for each tool and for Ask first, and it copies the lines your AI
app's settings need.

## When something goes wrong

Rivet Manager changes nothing until a download is complete and checked, so a failure leaves the
version you had.

- **The download stopped.** It tries four times, carrying on from where it stopped. If it still
  fails, the half download is kept in `~/.cache/rivet-manager/downloads` and the next try
  carries on from there.
- **"Doesn't match its checksum"** or **"has no checksum"**: the archive is refused. Try again;
  if it keeps happening, the release itself is broken, so report it.
- **Not enough space**, or **can't write to `~/.local/bin`**: it checks both before
  downloading. Free some space, or fix the folder's owner, and try again.
- **The installer failed**: the previous version is put back, and the message ends with the
  installer's last line of output.
- **"Installing 0.7.1 didn't finish"**: the install was cut off (the power went, or Rivet Manager
  was stopped halfway). **Reinstall** puts that version in again, and so do Update All and
  `rivet-tui update`. Closing the window while something installs asks first, then waits for it
  and closes.
- **GitHub's limit on checks is used up**: GitHub allows 60 checks an hour from one address.
  The message says when to try again. Set `GITHUB_TOKEN` (any token, no scopes needed) and the
  limit is 5,000.
- **"Another Rivet Manager is installing it"**: the window, the tray and the terminal take turns
  on each app. Wait for the other one to finish.
- **An app shows "from Flatpak" or "from your system's packages"**: update it with that package
  manager. Rivet Manager never replaces it.

## Build and run

```sh
cargo build --release -p rivet-manager
utilities/rivet-dev install manager                      # into ~/.local/bin and the app launcher
./target/release/rivet-manager
```

Or `utilities/rivet-dev install manager`. Rivet Manager can then install itself from its
releases into `~/.local/bin` like the others, and the tray's sign-in entry follows it.

## Where things are

| What | Where |
| --- | --- |
| Settings | `~/.config/rivet-manager/settings` |
| The tray's sign-in entry | `~/.config/autostart/rivet-manager-tray.desktop` |
| The last releases list | `~/.cache/rivet-manager/releases.json` |
| Softcore's login screen entry | `/usr/share/wayland-sessions/softcore.desktop`, `/usr/local/bin/softcore-session` |
| Downloads in progress | `~/.cache/rivet-manager/downloads` |
| Source and compiled files for builds, and each app's last build log | `~/.cache/rivet-manager/source`, `~/.cache/rivet-manager/logs` |
| Which apps build from source | `build_from_source` in the settings, and `~/.config/rivet-manager/builds` |
| Programs it installs | `~/.local/bin` (or `$XDG_BIN_HOME`) |

For testing: `RIVET_WELCOME_REPO=owner/name` looks at another repository's releases,
`RIVET_WELCOME_RELEASES=FILE` reads the list from a file (GitHub's JSON) instead, and
`RIVET_WELCOME_API=URL` talks to a stand-in for GitHub's API. `utilities/rivet-dev welcome-e2e`
runs the whole cycle against one: the last release updates itself to this build, which then
installs, updates and removes apps.
