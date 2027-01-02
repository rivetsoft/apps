# Changelog

## 0.13.0

- **Tools from seven more apps.** `rivet-tui mcp` now also offers the tools of Rivet Vice, Rivet Reader, Rivet Terminal, Rivet FTP, Rivet Cinema, Rivet Snip and Rivet Shell. Reading a terminal or your notifications asks you first unless you turn that off, and running a command always asks.
- **Straight columns.** `rivet-tui list` makes its name column as wide as the longest name, so Rivet Manager TUI's row lines up with the rest.

## 0.12.0

- **rivetctl is now Rivet Manager TUI.** It's still Rivet Manager in the terminal, and its program is `rivet-tui`. Update an installed rivetctl, with `rivetctl update` or Rivet Manager, and it becomes this one, keeping your per-app channels and any apps you've held at a version. The `rivetctl` command keeps working for now and reminds you of the new name. If an AI app uses its tools, the command is now `rivet-tui mcp`.
- **Rivet CLI is now Rivet Build.** It's listed under Utilities, and `rivet-tui install build` installs it.

## 0.11.0

- **Plays nice with dnf, apt and pacman.** rivetctl asks rpm, dpkg or pacman which apps your system's packages installed, and leaves those to them. On the Stable channel it stops updating its own copy when that copy sits in front of a package's, and says how to remove it. On Alpha or Edge, `rivetctl install` puts that channel's newer version in front of the package's. `list --json` names the package.

## 0.10.0

- `rivetctl build gaugectl` installs it: its version wasn't read, so the build was taken for one that doesn't start and removed again.
- A check for updates made while the disk was full no longer hides the releases that came out since: the list is asked for whole again next time.
- `rivetctl pin APP VERSION` moves an app that's already kept at another version, as `rivetctl install APP@VERSION` says it does. It answered "it's kept at" before.
- An app whose installed version was withdrawn is offered the newest good version on your channel, even when that's an older one, and says its version was withdrawn. Nothing was offered before when the fix was on another channel.
- A system update with a keyring in it no longer says nothing was updated when the second password isn't given: the keyring is in by then, so it says so and names the command that finishes the rest.
- An app whose install was cut off says so in the list, and `rivetctl update` installs it again.
- The copy kept for putting the previous version back is checked before it's used, and going back no longer needs free space on a full disk.
- A newly installed app is given longer to answer before its install is taken for one that doesn't start and the old version is put back.
- An update is written through to the disk before it takes the old version's place, so a power cut just after it can't leave an empty program behind on filesystems like XFS.
- The room an install needs now counts the copy kept for putting the old version back, and a full disk is said as one in any language instead of as the installer's last line.
- A check for new apps that failed, such as one made offline at sign-in, is tried again after 15 minutes instead of six hours.
- A new catalog that can't be saved on a full disk no longer drops the list back to the one built in.
- An installer that runs out of time is stopped along with everything it started, and half-copied files left by an install that was cut off are cleared before the next one.
- An app you installed that is later held back from release stays in the list without `--held`, so you can still remove it.
- A plugin update that can't be put in place leaves the plugin you had, and folders left in the plugins folder by an install that was stopped partway are cleared at the next one.
- Updating to an edge build that was replaced by a newer one since the list was read installs the newer one, where it said the download was missing before.
- Checking for updates reads one signed list of releases, where it read GitHub's own list page by page. A check no longer counts against GitHub's hourly limit, and an app stays in the list however many releases there have been since its last one.
- **Rivetsoft's apps.** The list's header and what AI assistants read now call them by that name.
- `rivetctl install softcore` lists the desktop on the login screen as Rivetsoft. The Softcore entry an earlier version put there goes away, unless Softcore was also installed for everyone by hand.

## 0.9.0

`rivetctl system-update` for Rivet Mixtape, and an AI assistant can't say you agreed when you didn't.

- **Harder to fool.** Adding Softcore to the login screen hands its script straight to the password prompt, so nothing can swap it while you type. A catalog older than the one rivetctl already has is turned away, the catalog it keeps is checked against its signature every time it's read, and a download has to be a plain file from a web address.
- **`rivetctl mcp` asks you, not only the assistant.** When an AI program can put a question to you, installing, updating, pinning or removing an app or a plugin waits for your yes, even when the assistant says you agreed.
- A version pulled for a bug or security hole is never offered or installed.
- **Ready to hold downloads to a signature.** rivetctl can check that a download was built by Rivet's own release workflow, not just that it arrived whole. It switches on app by app as their releases start being signed.
- **`rivetctl system-update`.** On Rivet Mixtape it lists the system's updates with their sizes and installs them, pacman's packages first, then Flatpak apps; `--check` only lists them (and exits with 2 when there are any), `--yes` skips the question, `--json` works with `--check`. On other systems it names the updater you already have until `rivetctl system-update on`, which goes through PackageKit, or pkg on FreeBSD.

## 0.8.0

Softcore on FreeBSD, one command away.

- **Softcore on FreeBSD.** On FreeBSD, Softcore is in the list too and installs for you alone. To put it on the login screen, run its own `install.sh` or `sudo softcore install --system`.

## 0.7.0

The little tools get a group of their own, no window required.

- **A Utilities group.** Rivet Icons, Rivet Cursors and Rivet Fetch are listed together, and Rivet Icons and Rivet Cursors can now be installed on their own.
- On FreeBSD, building from source now compiles fewer crates at once on a computer with little memory, as it does on Linux.

## 0.6.0

Plugins, source builds that leave you some processor, and a straight answer about where that packaged app came from.

- **Plugins.** `rivetctl plugin` lists, installs, updates, removes and turns on or off the plugins for Rivet Notes, Edit and Files, from the same list as Rivet Manager's Plugins view. Its MCP server gets `list_plugins`, `install_plugin`, `turn_plugin` and `remove_plugin`; the last three ask before they change anything, like the others.
- Apps set to build from source in Rivet Manager are built from source by rivetctl install and update too.
- A build compiles half as many crates at once as there are processors, so the computer stays usable.
- Stopping a build (Ctrl+C, or closing the terminal or window) also stops the compilers it started.
- Apps from your system's packages or Flatpak show where they came from in `rivetctl list` ("0.8.0 (package)") instead of "(elsewhere)", along with a newer release when there is one. `rivetctl update` names those newer releases and where to update them, instead of saying every app is up to date.
- `rivetctl channel` names apps on a per-app channel by their names ("Rivet Notes follows alpha instead."), as `rivetctl channel notes alpha` does, instead of by their ids.
- **FreeBSD downloads, as an early alpha.** On FreeBSD 15 (x86_64), rivetctl installs most Rivet apps ready-built from their releases. `rivetctl build` still builds the ones with no download yet.

## 0.5.0

rivetctl downloads its list of apps now, and putting an app back after a failed update survives a Ctrl+C halfway through.

- **rivetctl downloads its list of apps** instead of carrying it, so a new app shows up with its real name, words and icon as soon as it's released, without a new rivetctl. `rivetctl catalog refresh` downloads it now, and `rivetctl catalog` and `rivetctl doctor` say where it came from.
- When a newer list needs a newer rivetctl, rivetctl says to update itself (`rivetctl update rivetctl`), and an app that needs a newer rivetctl to install is marked as such in `rivetctl list`.
- **A safer rollback.** Putting an app back after a failed update or build no longer removes it first. Each file goes back in place, and what the update added is removed after, so Ctrl+C halfway leaves the app there. If that's interrupted, the next try goes back to the version from before. Rivet Reader's PDFium and Rivet Shell's own plugins come back too.
- `rivetctl update` checks again just before it installs: it no longer updates an app kept at its version in the meantime, or installs an older version over a newer one Rivet Manager just installed.
- Removing Rivet Files first stops it from being the desktop's file picker, so other apps' Open and Save windows keep working. Removing Rivet Reader takes its PDFium with it, and removing Rivet Shell turns off its service.
- `rivetctl install greeter` says how to install Rivet Greeter, now that it has releases: it's installed for everyone with the `install.sh` in its download, not by rivetctl. Before, it said Rivet Greeter was held back.
- `rivetctl list` and `rivetctl install cinema` have Rivet Cinema on every channel, now that it has releases. Before, only the Edge channel had it.
- `rivetctl doctor` names `libmpv1` for Rivet Cinema on Ubuntu 22.04 and the systems built on it, where `libmpv2` isn't a package.
- rivetctl only installs a download built for your system as well as your processor. On a system with no Rivet downloads, such as FreeBSD, it says so and points you to `rivetctl build`, instead of installing Linux files.
- On FreeBSD, rivetctl no longer lists Softcore, which doesn't build there yet, and `rivetctl doctor` and a failed `rivetctl build` give FreeBSD's install command (`sudo pkg install …`).
- rivetctl says "per-app channel" where it used to say "its own channel" or "(its own)", in `rivetctl channel`, `rivetctl list` and the full-screen list, so it's clear what the setting does. Which channel each app follows is unchanged.
- Each app's line in the list matches its summary everywhere else, so the Rivet apps describe themselves the same way here, in your launcher and on the website.

## 0.4.0

Your AI assistant can now use Files, Notes, Edit and the other Rivet apps with tools, and it asks before it changes anything.

- **Use the installed Rivet apps from your AI program.** `rivetctl mcp` now offers every installed app's tools beside its own, named for the app (`notes_search`, `files_list`, `calendar_add_event`), and they work with the apps' windows closed. Before one of them changes something, rivetctl asks you through your AI program (Claude Code asks in its own window). A tool that destroys something always asks. Add it with `claude mcp add rivet -- rivetctl mcp`.
- **Turn tools off.** Rivet Manager's Settings has an AI Tools page for rivetctl's own tools, and each app's Preferences has one for its tools. A tool that's off isn't offered.
- **A Modern icon.** Packages now install its cleaner Modern icon. The Retro one is still in `data/`.
- `rivetctl install cli` installs the Rivet CLI, the `rivet` command, now that it has releases. A `rivet` that is an older Rivet Files, in `~/.local/bin` or from a package, is never taken for it, installed over or removed; installing the Rivet CLI then asks you to update Rivet Files first.
- `rivetctl list` and `rivetctl install longshot` have Rivet Long Shot on every channel, now that it has releases. Before, only the Edge channel had it.

## 0.3.0

- **Rivet Files under its new command.** Rivet Files' command is now `rivet-files`. Installing, updating or removing it takes the old `rivet` away when that is Rivet Files, and leaves any other program by that name alone.

## 0.2.1

- **Softcore updates reach your session.** `rivetctl install softcore` and updates point the login screen at the Softcore rivetctl installed when it starts another copy, asking for your password; `rivetctl doctor` and the list say when it does.

## 0.2.0

- **rivetctl's first release, and it's stable.** Rivet Manager and `rivetctl` itself install
  and update it, and every release has an AppImage beside the archive.
- **`rivetctl doctor` lists what each installed app does without.** For every app, the optional
  programs and libraries it uses (ffmpeg, grim, libmpv, a keyring and the rest) with what each
  adds, the command that installs a missing one on your system (dnf, rpm-ostree, apt, pacman or
  zypper), and one command for all of them. It also checks PATH, Softcore's place on the login
  screen, Rivet Files as the file picker and the tray. A missing optional piece no longer makes
  it exit with status 1; only something set up that isn't working does. `--json` and the MCP
  server's `doctor` tool give the same report. It's the same check as Rivet Welcome's new Doctor
  page.
- **Keep an app at a version.** `rivetctl pin APP` keeps it at the version it has, and
  `rivetctl pin APP VERSION` installs that version first, older or newer. `update`, Update All
  and Rivet Welcome then leave it alone, while `list` shows it in the kept column with the update
  that's waiting. `rivetctl unpin APP` lets it update again. In the full-screen list, p keeps the
  selected app or lets it go. `--json` and the MCP server's new `pin_app` tool do the same.
  Softcore and rivetctl itself can be kept too.
- `rivetctl install APP@VERSION` installs that exact version, and says how to keep it there.
- `rivetctl build` keeps the version that was installed until the new build answers with the
  version its source says, and puts it back when it doesn't start or says another version.
- Programs from a release go into place as a copy that's renamed over the old one, so rivetctl
  can update itself while it's running.
- rivetctl's nightly edge builds keep going out while it's held back from release, so people on
  the Edge channel can install it from Rivet Welcome or rivetctl.
- On the Edge channel, `rivetctl list` and `install` also offer Rivet Long Shot, Rivet Reader and
  Rivet Cinema, whose nightly edge builds go out while they're held back from release.
- **Softcore, the compositor**, is in the list under Desktop. `rivetctl install softcore`
  installs or updates it and puts it on the login screen, saying why before sudo asks for your
  password. When the password isn't given, it says Softcore won't show at login yet and that
  installing again tries again. `rivetctl remove softcore` takes it off the login screen too. If
  libraries it needs are missing, it names them and installs nothing. The MCP tools do the same,
  through the desktop's password window. `rivetctl build softcore` builds it from source and puts
  it on the login screen the same way.
- **rivetctl, a new program**: install, update and remove the Rivet apps from the terminal. Run
  it on its own for a full-screen list of every app by category, with what's installed and
  what the stable, alpha and edge channels offer, and each install's progress.
- Commands for scripts: `list`, `install`, `update`, `remove`, `channel` and `doctor`, with
  `--json` for their output.
- Give one app a channel of its own with `rivetctl channel notes edge`. Rivet Welcome follows it
  too, and doesn't move that app back.
- `rivetctl build fetch@main` builds an app from source at a branch, tag or commit and installs
  it.
- `rivetctl doctor` says what's missing for the apps to run here, such as libmpv for Rivet
  Cinema, and what to install.
- `rivetctl mcp` lets an AI assistant see the apps and install, update or remove them. It asks
  for a confirmation before anything changes.
- rivetctl is now Rivet Manager for the terminal. It reads Rivet Manager's settings and kept versions, and moves Rivet Welcome's over the first time it runs. `rivetctl install welcome` still works and installs Rivet Manager.
- **Build from source in the full-screen list.** b builds the selected app from `main`, and
  Space marks several to build in a row, held and unreleased apps too (h shows them). The new
  menu (m) has Build from Source beside the other actions. While it builds, the screen follows
  cargo: what it's compiling, how many crates of how many, which app of how many and the time so
  far, over a log that scrolls. Esc stops the build and leaves what was installed as it was. A
  failed build shows cargo's error, keeps the whole log (l opens it), and when the build stopped
  for missing development files, a C compiler or pkg-config, the command that installs them on
  your system. It's the same build as `rivetctl build`, under the same lock as Rivet Manager.
- `rivetctl update` names the apps kept at a version when it has nothing to install, instead of
  saying every app is up to date.
- The full-screen list describes Rivet Manager as an app of its own, not as "this app".

