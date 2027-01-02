# Changelog

## 0.15.0

- **No false crash window.** Rivet Manager no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-manager --help | true`.
- **Tools for AI assistants.** An AI app can see which of Rivetsoft's apps and plugins you have, install, update and remove them, turn plugins on or off, keep an app at a version, and check what your apps are missing. The AI Tools page in Settings has a switch for each tool. A change asks you first unless you turn that off, and removing something always asks. The command is `rivet-manager mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-manager mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Settings copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.

## 0.14.0

- **rivetctl is now Rivet Manager TUI, and Rivet CLI is now Rivet Build.** Their programs are `rivet-tui` and `rivet-build`. If you have either one installed, Rivet Manager finds it under its old name and offers the new one as its update. The old commands, `rivetctl` and `rivet`, keep working for now. Rivet Manager TUI is listed right after Rivet Manager, and Rivet Build is under Utilities.
- **Your comments stay put.** Rivet Manager keeps the comments and blank lines you write in its settings file when it saves. Saving used to throw them out.

## 0.13.0

- **Plays nice with dnf, apt and pacman.** Rivet Manager asks rpm, dpkg or pacman which apps your system's packages installed, and leaves those to them. When its own copy of an app sits in front of a package's on the Stable channel, it stops updating that copy and says to remove it. On Alpha or Edge, which the packages don't carry, it offers that channel's newer version beside the package.
- **Just the apps.** Rivet Manager no longer offers Softcore and Rivet Shell as new installs: the Rivetsoft desktop comes from its packages or Rivet Mixtape, and rivetctl still installs both for your user. A Softcore or Rivet Shell that Rivet Manager installed before stays under Desktop, where it keeps updating and can be removed.

## 0.12.0

- The style choice in Settings wraps onto a second row in a narrow window instead of being cut off.
- A check for updates made while the disk was full no longer hides the releases that came out since: the list is asked for whole again next time.
- The System view no longer says "Everything is up to date" about your apps while system updates are waiting.
- The "System updates are ready" notification goes away once the system is updated.
- In Glass and Aged Beige, the apps' icons in the list are the Modern ones, as each app's own icon already was. Only Retro draws the Retro ones.
- An app whose installed version was withdrawn is offered the newest good version on your channel, even when that's an older one, and says its version was withdrawn. Nothing was offered before when the fix was on another channel.
- A system update with a keyring in it no longer says nothing was updated when the second password isn't given: the keyring is in by then, so it says so and names the command that finishes the rest.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- Closing the window while apps are installing or updating, or while a system update runs, asks first and then closes once they're done, instead of cutting them off.
- An app whose install was cut off (the power went, Rivet Manager was stopped) says so on its card, with Reinstall. Update All and the tray put it right too.
- The copy kept for putting the previous version back is checked before it's used, and going back no longer needs free space on a full disk.
- Update All installs two apps at a time and the rest wait their turn, instead of starting every download at once.
- A newly installed app is given longer to answer before its install is taken for one that doesn't start and the old version is put back.
- An update is written through to the disk before it takes the old version's place, so a power cut just after it can't leave an empty program behind on filesystems like XFS.
- The room an install needs now counts the copy kept for putting the old version back, and a full disk is said as one in any language instead of as the installer's last line.
- A check for new apps that failed, such as one made offline at sign-in, is tried again after 15 minutes instead of six hours.
- A new catalog that can't be saved on a full disk no longer drops the list back to the one built in.
- An installer that runs out of time is stopped along with everything it started, and half-copied files left by an install that was cut off are cleared before the next one.
- An app you installed that is later held back from release stays in the list, so you can still remove it.
- A plugin update that can't be put in place leaves the plugin you had, and folders left in the plugins folder by an install that was stopped partway are cleared at the next one.
- Updating to an edge build that was replaced by a newer one since the list was read installs the newer one, where it said the download was missing before.
- Checking for updates reads one signed list of releases, where it read GitHub's own list page by page. A check no longer counts against GitHub's hourly limit, and an app stays in the list however many releases there have been since its last one.
- **From Rivetsoft.** The About page in Settings now says who the app is from.
- With Rivet Shell installed, the choices for system updates, the tray and versions are on the Updates page of Rivet Shell's Settings, and Preferences links there.
- Settings changed elsewhere are picked up while the window is open.
- **Rivetsoft's apps.** The window, tray and notifications now call them by that name.
- Installing Softcore lists the desktop on the login screen as Rivetsoft. The Softcore entry an earlier version put there goes away, unless Softcore was also installed for everyone by hand.
- The empty Online Accounts page now reads the same wherever it shows.

## 0.11.0

Now updates the whole system on Rivet Mixtape, and got harder to fool on every system.

- **Harder to fool.** Adding Softcore to the login screen hands its script straight to the password prompt, so nothing can swap it while you type. A catalog older than the one Rivet Manager already has is turned away, the catalog it keeps is checked against its signature every time it's read, and a download has to be a plain file from a web address.
- In the tour, Enter presses the button the keyboard is on, so Skip and Back do what they say instead of going to the next step.
- At a bigger text size, app cards grow to fit their names and descriptions instead of cutting them off.
- With a screen reader, the window is called Rivet Manager, and a card's buttons say which app they're for ("Open, Rivet Files").
- A version pulled for a bug or security hole is never offered or installed.
- **Ready to hold downloads to a signature.** Rivet Manager can check that a download was built by Rivet's own release workflow, not just that it arrived whole. It switches on app by app as their releases start being signed.
- A GitHub token set for checking releases (`GITHUB_TOKEN`) goes to curl on its input, never on its command line, where other users of the computer could read it. rivetctl does the same.
- **System updates, on Rivet Mixtape.** Rivet Manager is the system updater there: a System view lists what would change and how much it downloads, and one Update Now covers Arch's, CachyOS's and Rivet's packages and your Flatpak apps. It says beforehand when a new kernel means a restart, points at Snapper or Timeshift when one keeps snapshots, and afterwards lists any settings files left to merge. The tray shows when system updates are ready, and its notification has an Update button.
- **Out of the way everywhere else.** On other systems, the Updates page in Settings names the updater you already have (GNOME Software, Discover, Pamac and the like) with a button to open it. You can turn on Manager's own system updates there, which go through PackageKit, or pkg on FreeBSD.
- The Plugins view reads the plugin list from the marketplace index, one file for the apps and Rivet Shell, and from the apps' own list when the index can't be reached.

## 0.10.0

Softcore turns up in the list on FreeBSD, and Aged Beige finally admits which thing you've selected.

- **Softcore on FreeBSD.** On FreeBSD, Softcore is in the list too and installs for you alone. To put it on the login screen, run its own `install.sh` or `sudo softcore install --system`.
- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.

## 0.9.0

Manages your apps in Aged Beige now, like it's 1998 and you have a spare afternoon.

- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.8.0

The little tools get a shelf of their own.

- **A Utilities section.** Rivet Icons, Rivet Cursors and Rivet Fetch sit together below the apps, and Rivet Icons and Rivet Cursors can now be installed on their own.
- On FreeBSD, building from source now compiles fewer crates at once on a computer with little memory, as it does on Linux.

## 0.7.0

Build apps from source, collect plugins, and read all about it in six more languages.

- **Build from source.** Build an app on your computer instead of downloading it: pick Build from Source on its card, or turn on Build apps from source under Settings → Updates. It lists what the build needs first, shows progress you can cancel, and builds each update from the new release's tag.
- **Plugins.** A new Plugins view lists the plugins for Rivet Notes, Edit and Files, the ones you have and the ones in the plugin list, with Install, Update, Remove and each one's switch. One install reaches every app a plugin adds to, and each stays off until you turn it on.
- **Rivet Manager speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them. The apps' names and descriptions stay in English for now.
- The Doctor names your system's CJK font package when your language is Chinese, Japanese or Korean and no font for it is installed.
- **FreeBSD downloads, as an early alpha.** On FreeBSD 15 (x86_64), Rivet Manager installs most Rivet apps ready-built from their releases. An app with no FreeBSD download yet shows that it has none.
- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.

## 0.6.1

Rivet Manager stops carrying its list of apps around and downloads it instead, so a new app shows up the day it's released. Plus a real toolbar, and cards that finally line up.

- **Rivet Manager downloads its list of apps** instead of carrying it, so a new app shows up with its real name, words and icon as soon as it's released, without a new Rivet Manager. It checks for a new list when it checks for updates, at most every few hours, or now with Check for Updates, and keeps the last list it could use for when it's offline.
- When a newer list needs a newer Rivet Manager, it says "Update Rivet Manager to see the latest apps", with the update, and an app that needs a newer Rivet Manager to install is marked as such.
- **A real toolbar.** The window has one now: Rivet Manager's icon and name, the views, and a search box that finds apps by name and description. Under it, All, Installed and Updates pick which apps show, beside Update All and a button that checks for updates. A bar along the bottom says how many updates are ready and when Manager last looked.
- **Cards that line up.** Every app's card is the same height, with its description, a line with what's going on and the installed version, and its buttons in a row along the bottom: Open and Update (with the new version's number), or Install. Edge builds say just Update, with the build's day on the card.
- A card shows Edge, Alpha or Stable only when that app gets a different channel than the rest.
- In a narrow window the views fold into one menu, the cards go one across and their buttons keep to their own row, so nothing is drawn over anything else.
- In a wide window a card's buttons keep to a sensible size at its right, under the version, instead of stretching across the card.
- Rivet Manager only offers a download built for your system as well as your processor. On a system with no Rivet downloads, such as FreeBSD, it says "No download for this system" instead of offering Linux files or calling every app unreleased.
- On FreeBSD, Rivet Manager says an app was built from source on this system, and lists the apps it has no download for under "Build from source", each with its rivetctl build command, instead of "Coming soon".
- On FreeBSD, Rivet Manager no longer lists Softcore, which doesn't build there yet, and its Doctor gives FreeBSD's install command (`sudo pkg install …`) for what an app is missing, Rivet Reader's PDFium included.
- Rivet Cinema is in the list on every channel, marked Alpha, now that it has releases. Before, only the Edge channel had it.
- Doctor names `libmpv1` for Rivet Cinema on Ubuntu 22.04 and the systems built on it, where `libmpv2` isn't a package.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.

## 0.6.0

Rivet Manager goes stable, and its window notices what changed while you were looking elsewhere.

- **Rivet Manager is stable.** Its releases are full releases from now on, and its own card says Stable instead of Alpha.
- **The window keeps up with changes made elsewhere.** An app installed, updated, removed or kept at its version by the tray, rivetctl or a terminal shows within a few seconds, with no need to open the window again.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **A Keyboard page** in Settings lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus show the keys you chose.
- **Ctrl+, opens Settings**, F1 or Ctrl+? opens its Keyboard page, and Quick Actions (Ctrl+Shift+P) runs any action by its name.
- Ctrl+W closes the window, as it did, and the File menu now shows it beside Quit (Ctrl+Q).
- Keys no longer fire with an extra Shift or Alt held, and letters follow your keyboard layout.
- **An Online Accounts page** in Settings: every account the Rivet apps share, which apps use each one, Add Account, a new password or a fresh sign-in, and Remove for every app at once. Your own Google and Microsoft apps are listed there too.
- **Safer rollback.** Putting an app back after a failed update no longer removes it first. Each file goes back in place, and what the update added is removed after, so closing the window halfway leaves the app there. If that's interrupted, the next try goes back to the version from before. Rivet Reader's PDFium and Rivet Shell's own plugins come back too.
- A failed update no longer leaves Rivet Welcome, or a Rivet Manager still started as `rivet-welcome`, missing: it's put back as it was.
- The tray no longer updates an app you've kept at its version since it last checked, and neither the tray nor the window installs an older version over a newer one installed in the meantime.
- Removing Rivet Files first stops it from being the desktop's file picker, so other apps' Open and Save windows keep working. Removing Rivet Reader takes its PDFium with it, and removing Rivet Shell turns off its service.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- Settings' headings in the Retro style show their letters again, where they showed boxes.
- Each app's line in the list matches its summary everywhere else, so the Rivet apps describe themselves the same way here, in your launcher and on the website.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.

## 0.5.1

Three more for the list: Rivet Reader, Rivet Long Shot and the Rivet CLI. Settings gets a sidebar, too.

- When a Rivet Welcome from before the rename is still on the computer beside Rivet Manager, Rivet Manager's own row offers Remove Rivet Welcome in its … menu, and `rivet-manager remove-welcome` does it from a terminal. Its settings are Rivet Manager's already and stay.
- rivetctl is in the list on the Stable channel, now that it has releases.
- **Settings looks like Rivet Shell's Settings.** Its parts are pages in a sidebar that runs the view's full height: Updates, Style, Look, Where apps go and About, each with its title and a line on what it's for at its top.
- **Softcore updates reach your session.** When the login screen starts a copy of Softcore other than the one Rivet Manager installed (as an install by hand with `install.sh` did), installing or updating Softcore points the login screen at the installed one, after asking for your password. The entry it replaces is kept beside it as `softcore.desktop.before-rivet`, and the copy in `/usr/local/bin` stays. Doctor says "Your Softcore session runs … , not the installed …" with a Use the Installed One button, and says when the session running now started from an older copy.
- Saving settings keeps lines this version doesn't know, so going back to an older version no longer drops settings a newer one wrote.
- **A toolbar like the other apps'.** The title block is gone: the views are a switch in the toolbar, beside a menu button with Check for Updates, Update All, the views, the introduction and About. On Rivet Shell, the menus show on the panel's App Menu instead.
- **Appearance page.** Style and Look are one page, the one every Rivet app has, which adds the accent color and the text size.
- The release channel is a switch, and About shows Rivet Manager's icon.
- Progress bars, spinners, buttons and the Remove button are the ones every Rivet app shares.
- After a crash, Rivet Manager shows what went wrong the next time it opens, with a way to report it on GitHub.
- Rivet Files' command is now `rivet-files`. Updating it takes the old `rivet` away when that is Rivet Files, and leaves any other program by that name alone.
- **A build from source leaves the launcher alone.** Run from a cargo `target` folder, with `RIVET_DEV=1` or for a screenshot, Rivet Manager no longer puts its launcher entry or its tray's sign-in entry in your folders, so they never point at a build that `cargo clean` deletes. `RIVET_DEV=0` lets a build write them.
- **Help > About Rivet Manager and the View menu** close the introduction when it's showing, so what you picked comes up.
- **AI Tools in Settings.** A new page lists what AI assistants can do through rivetctl (list, install, update, pin and remove apps). You can turn any of these tools off.
- **New toolbar and sidebar icons.** Refresh, the Settings pages and the rest now come from Rivet's own icon set: a thin line with a soft accent tone in Modern, and a stronger line in Retro, with a dot screen in larger areas and a hard accent shadow at small sizes.
- **A Modern icon.** Rivet Manager and the apps it lists show their cleaner Modern icons in Modern and their Retro ones in Retro. The window, the tray and the launcher change when the style does.
- **Rivet Cloud is now Burrow Bubble.** Its view has the new name. This computer's pairing carries over the first time Rivet Manager reaches the server, so there's nothing to pair again.
- Rivet Reader is in the list on every channel, now that it's released. It was on the Edge channel only before.
- The Rivet CLI is in the list, as an alpha: `rivet`, the command for making, checking and releasing Rivet apps. A `rivet` that is an older Rivet Files, in `~/.local/bin` or from a package, is never taken for it, installed over or removed; installing the Rivet CLI then asks you to update Rivet Files first.
- Rivet Long Shot is in the list on every channel, marked Alpha, now that it has releases. Before, only the Edge channel had it.

## 0.5.0

- Rivet Welcome is now Rivet Manager. Rivet Welcome updates itself into Rivet Manager and keeps its settings, the versions you kept and the tray; `rivet-welcome` still starts it.
- Rivet Cloud, the server you host yourself, is early and not released yet: the features below that use it need a server built from source or its edge image.
- **A Rivet Cloud page**, beside Apps, Doctor and Settings: pair this computer, change the server's
  address or forget it, see whether the server answers and who you're signed in as, and for each
  installed app that syncs, turn its sync on or off, see when it last synced and choose what AI can
  read. It reads like each app's own Rivet Cloud page, in the same words and order.
- **Doctor**, a new page beside Apps and Settings, lists each installed app's optional programs
  and libraries, such as ffmpeg, grim, libmpv or a keyring, with what each one adds. A missing
  one comes with the command that installs it on your system (Fedora, Debian and Ubuntu, Arch or
  openSUSE) and a Copy button. It also checks that `~/.local/bin` is on PATH, that Softcore is
  on the login screen, that Rivet Files still works as the Open and Save window, and that
  something shows Rivet Manager's tray icon, with a button where Rivet Manager can fix it itself.
- Group and section headings use sentence case (Get more apps, Coming soon, Where apps go), and the Edge channel's note says nightly builds are early and can break.
- **Keep This Version**, in an app's … menu, keeps the app at the version it has. Its card is
  marked Kept and still says when a newer version is out, but Update All, the tray's count and
  its notifications leave it alone until you choose Allow Updates in the same menu. Removing an
  app lets go of it.
- On the Edge channel, apps with no stable or alpha release yet are listed with the others, from
  their nightly edge builds.
- **Modern or Retro**: Rivet Manager follows the desktop's style, chosen in Rivet Shell's settings,
  and Settings → Style can keep it Modern or Retro on its own. Retro draws the app cards, the
  Settings cards, the Apps and Settings switch, the quick panel and menus with square 4 px corners,
  quiet ink outlines and hard shadows, as on Rivet's website, with full ink for what you choose,
  press or point at. Group headings sit on tags. For full ink everywhere, set Retro to Loud on the
  Appearance page of Rivet Shell's settings.
- **Softcore, the compositor.** It's listed beside Rivet Shell under Desktop, and installs and
  updates like the apps. Installing it also puts it on the login screen, which asks for your
  password once. If that doesn't happen, its card says Softcore won't show at login yet and has
  Add to Login Screen to try again. Removing it takes it off the login screen too.
- Rivet Shell and Softcore sit together at the top of the list, under Desktop, whatever their
  state.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- **Edge versions.** Choose Stable, Alpha or Edge under Versions in Settings. Edge installs a
  build of each app's newest code, made every night, and shows which commit and day it's from.
  Going back to Stable or Alpha replaces the edge builds with the releases, even though their
  version numbers are lower. "Offer alpha versions of stable apps" from 0.4.0 carries over as
  Alpha.
- **No false "busy" message.** Installing, updating or removing an app right after the last job
  on it finished no longer sometimes says another Rivet Welcome is working on it.
- A short introduction with Rivet the mascot opens the first time: what Rivet Manager is for, installing and updating, the Doctor page and Rivet Cloud. Skip it any time, and open it again from Settings with Show the Introduction.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.4.0

- **Stable versions first.** An app with a stable release is updated to its next stable release,
  and its alpha versions are left out. Turn on "Offer alpha versions of stable apps" in Settings
  to get them too. An app with no stable release yet still gets its alpha versions.
- **Every release is checked.** A download with no published SHA-256 sum is refused instead of
  installed unchecked, and only the archive with the app's exact name is used.
- **Downloads survive a bad connection.** A download that stops picks up where it left off,
  with up to four tries, and one that stalls is stopped instead of hanging.
- **Nothing is half-installed.** Before downloading, Rivet Welcome checks there's room on the
  disk and that it can write to the folder the programs go in. If an app's installer fails, the
  version you had before is put back.
- **Clearer messages when something goes wrong**: a full disk, a release with a file missing,
  or GitHub's limit on checks, with the time you can check again.
- **Checks are lighter.** Every release is read, not only the newest hundred, and an unchanged
  list costs nothing against GitHub's limit. Set `GITHUB_TOKEN` to raise the limit.
- **Flatpak and system installs are labeled** with where they came from, and left for that
  package manager to update.
- Two Rivet Welcomes (the window and the tray, or two terminals) no longer work on the same app
  at once.
- After Rivet Welcome updates itself, the tray restarts as the new version, and launchers never
  point at the old, deleted program. Removing Rivet Welcome also removes the tray's sign-in
  entry.

## 0.3.1

- An idle window follows desktop color changes right away.

## 0.3.0

- **A new icon**: the box the apps come in, with the apps on a shelf behind it, drawn in the website's colors with a plum outline and a hard shadow.
- **Rivet Snip is listed**, as coming soon until its first release. Then it installs and updates
  like the other apps.
- **Rivet Color is listed**, and installs and updates like the other apps.
- **Every Rivet app is listed**: Rivet Shell, Vice, Calendar and Fetch install and update here
  like the others. Rivet Fetch is a program for the terminal, so it has no Open button: run
  `rivetfetch` in a terminal.

## 0.2.0

- A new icon in Rivet's pink, to match the rest of the apps and the website.
- Clicking the tray icon again brings the open window forward instead of opening another one.
- Opened from an AppImage, Rivet Welcome is listed as running instead of offering to install
  itself. Install on This Computer is still in its menu if you want it in your app launcher.

## 0.1.0

The first version.

- Every Rivet app as a card: what's installed, what's released, and Install, Update, Open and
  Remove. Apps released after this version are found in the releases and offered too.
- Installs from the GitHub release archives for this computer, checked against their SHA-256
  sums, with each archive's own installer: programs in ~/.local/bin and the apps in the
  launcher, no password. Apps installed another way (a package, AUR) are shown and left alone.
- Looks for releases as soon as it opens, and from a tray icon that starts when you sign in:
  it checks then and every few hours, shows a dot and sends a notification when there are
  updates, and can install them all from its menu.
- `rivet-welcome check`, `list`, `install APP`, `update` and `remove APP` from a terminal.
