### Rivet Manager (apps/rivet-manager): installs and updates the Rivet apps from their releases,
### with a window, a tray icon and a command line. English is the source.
### The apps' names and one-line descriptions come from the catalog Rivet Manager downloads,
### not from this file, and stay in English for now.

## The window's views, in the toolbar and the View menu.

view-apps = Apps
view-plugins = Plugins
# The page that lists programs the installed apps use and what's missing. Like a doctor's checkup.
view-doctor = Doctor
view-cloud = Burrow Bubble
view-settings = Settings
# The toolbar's view switch, for screen readers and as the narrow switch's tooltip.
view-switch = View

## The menus. Buttons and menu items are Title Case in English.

menu-file = File
menu-view = View
menu-help = Help
# Tooltip of the toolbar's menu button.
menu-button = Menu

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page.

action-check_for_updates = Check for Updates
action-update_all = Update All
# The Preferences action, called Settings in Rivet Manager.
action-preferences = Settings
# Shows the introduction tour again.
action-introduction = Introduction
# Opens the GitHub page that lists every release.
action-releases_page = Releases Page
action-about = About Rivet Manager

## The Keyboard page: keys that can't be changed, in the introduction tour.

# A group heading on the Keyboard page: the keys of the introduction tour.
group-introduction = Introduction
key-next-step = Next step
key-step-back = Step back
key-skip-it = Skip it

## The toolbar and the status bar along the window's bottom.

# The search box's placeholder on the Apps view.
search-apps = Search apps
# The Doctor view's button that looks at the computer again.
doctor-check-again = Check Again
status-looking = Looking for Rivetsoft's apps…
# $error is why, as a clause in lower case ("couldn't reach GitHub").
status-check-failed = Couldn't look for updates: { $error }
status-up-to-date = Everything is up to date
# Shown when no Rivet app is installed yet.
status-pick-apps = Pick the apps you'd like
status-updates-ready = { $count ->
    [one] { $count } update is ready
   *[other] { $count } updates are ready
}
# At the status bar's right end, while looking for updates.
status-checking = Checking…
# At the status bar's right end. $ago is when, such as "3 minutes ago" or "just now".
status-checked = Checked { $ago }

## The Apps view.

apps-looking = Looking at what's installed…
# The filter's choices above the app cards.
filter-show = Show
filter-all = All
filter-installed = Installed
filter-updates = Updates
# The Updates filter with how many updates there are.
filter-updates-count = Updates ({ $count })
# The refresh button's tooltip. $keys is its keyboard shortcut, such as "Ctrl+R".
apps-check-tip = Check for Updates ({ $keys })
# A button that installs every update.
apps-update-all = Update All
# A button beside the note that a newer Rivet Manager is needed.
apps-update = Update
# Headings over groups of app cards.
group-desktop = Desktop
group-installed = Installed
group-get-more = Get more apps
group-coming-soon = Coming soon
group-build = Build from source
group-utilities = Utilities
# What each utility is, under its name on its card.
utility-fetch = This computer at a glance in the terminal, beside Rivet the mascot
utility-icons = Your apps on matching icon tiles, in your desktop's colors
utility-cursors = Modern, Retro, Glass and Beige cursor themes for any desktop
utility-build = Make, run, check, picture, bundle and release Rivetsoft apps
# $query is what was typed in the search box.
apps-no-match = No apps match “{ $query }”
apps-none-installed = Nothing installed yet. Pick an app under All.
# Under the list of apps: where Softcore and Rivet Shell come from now.
apps-desktop-elsewhere = For Softcore and Rivet Shell, use the Rivetsoft desktop's packages, Rivet Mixtape or rivet-tui.

## An app's card: its "…" menu.

card-remove-welcome = Remove Rivet Welcome
# Opens the release notes of the app's latest version.
card-whats-new = What's New
# Installs Rivet's own copy of an app that came from somewhere else (a package, Flatpak).
card-install-here = Install on This Computer
card-allow-updates = Allow Updates
card-keep-version = Keep This Version
card-remove = Remove…
# The "…" button's tooltip. $app is the app's name.
card-more = More for { $app }
# What a screen reader calls a card's button: its words, then the app, as in "Open, Rivet Files".
card-action = { $action }, { $app }
# For screen readers: the app's icon. $app is its name.
card-icon = { $app } icon

## An app's card: the tag after its name, when its version isn't from the channel the person picked.

tag-edge = Edge
tag-alpha = Alpha
tag-stable = Stable

## An app's card: the line under its description (left end), and the notes that replace it.

card-not-on-login = Not on the login screen yet
# $app is a compositor's name, such as Softcore.
card-login-other = The login screen starts a different { $app }
card-still-on-login = Still on the login screen
# Asks to confirm removing an app. $app is its name.
card-remove-ask = Remove { $app }? Its settings and your files stay.
card-running-appimage = Running from an AppImage
# $folder is the folder the running program is in.
card-running-from = Running from { $folder }
# An app installed some other way. $origin is where from, already capitalized, such as "From Flatpak" or "In /usr/bin".
card-left-alone = { $origin }, left as it is
card-updated-there = { $origin }, updated there
card-shadows-package = Your system's packages have this app too. Remove this copy to use theirs.
card-kept = Kept at this version
# $version is the newer version, such as "0.7.0" or "Dec 17 build".
card-kept-new = Kept at this version · { $version } is out
card-new-out = { $version } is out
card-newer = Newer than the latest release
card-built-here = Built from source on this system
# An install or update that was cut off before it was over. $version is the version that was going in.
card-interrupted = Installing { $version } didn't finish
# $day is the release's day, such as "Dec 17"; $size is the download's size, such as "7.3 MB".
card-released = Released { $day } · { $size }
card-no-download = No download for this system
card-not-released = Not released yet

## An app's card: the version at the line's right end.

# Before the installed version, as in "Installed · 0.6.0". A narrow place; keep it short.
card-installed = Installed
# Before the version that can be installed, as in "Available · 0.6.0". Keep it short.
card-available = Available
# A nightly (Edge) build, by its day. $day is a short day such as "Dec 17".
edge-build-day = { $day } build
# A short month name, used in short-day. $month is 1 for January to 12 for December.
month-short = { $month ->
    [1] Jan
    [2] Feb
    [3] Mar
    [4] Apr
    [5] May
    [6] Jun
    [7] Jul
    [8] Aug
    [9] Sep
    [10] Oct
    [11] Nov
   *[12] Dec
}
# A day this year, kept short: "Dec 17". $month is from month-short; $day is the day of the month.
short-day = { $month } { $day }
# A day in another year: "Dec 16, 2025".
short-day-year = { $month } { $day }, { $year }

## An app's card: the buttons and lines along its bottom. Buttons share a card's width, so keep them short.

card-working = Working…
card-cancel = Cancel
card-remove-button = Remove
# Puts a compositor (Softcore) on the login screen's list of sessions.
card-add-to-login = Add to Login Screen
# Makes the login screen start the copy installed here rather than another one.
card-use-installed = Use the Installed One
card-take-off-login = Take Off Login Screen
# Opens Rivet Shell's settings.
card-settings = Settings
card-open = Open
# For a command-line app. $program is the command, such as "rivetfetch".
card-run-in-terminal = Run { $program } in a terminal
# For a compositor. $app is its name.
card-choose-on-login = Choose { $app } on the login screen
# Switches from an Edge build to a released version. $version is the version, such as "0.6.0".
card-switch-to = Switch to { $version }
card-update = Update
card-update-to = Update to { $version }
card-install = Install
# On the card of an app whose install was cut off: installs it again.
card-reinstall = Reinstall
# $id is the app's short name, part of the command to type.
card-build-with = Build it with rivet-tui build { $id }
card-build-readme = Build it from source for now (see the README)
# On Rivet Manager's own card.
card-using-it = You're using it

## Notes under a card after something happened. $app is the app's name; $error is why, as a clause in lower case.

note-installed = { $app } { $version } is installed
# For Rivet Manager itself, which keeps running the old version until it's opened again.
note-installed-restart = { $app } { $version } is installed (open it again to use the new version)
note-install-failed = Couldn't install { $app }: { $error }
note-open-failed = Couldn't open { $app }: { $error }
# For a compositor (Softcore).
note-removed-settings = { $app } is removed (its settings are still here)
note-removed = { $app } is removed (its settings and your files are still here)
note-remove-failed = Couldn't remove { $app }: { $error }
note-welcome-removed = Rivet Welcome is removed. Its settings are Rivet Manager's now.
note-welcome-failed = Couldn't remove Rivet Welcome: { $error }
note-on-login = { $app } is on the login screen now
note-off-login = { $app } is off the login screen now
# $reason is why, as a clause in lower case.
note-still-on-login = The login screen still lists { $app }: { $reason }.
# $version is the version it stays at.
note-kept = { $app } stays at { $version } until you allow updates again
note-no-version = it doesn't say which version it is
note-updates-again = { $app } updates again
note-keep-failed = Couldn't keep { $app } at this version: { $error }
note-allow-failed = Couldn't allow updates for { $app }: { $error }
note-picker-on = Other apps open and save files with Rivet Files again
note-picker-failed = Rivet Files couldn't set up the file picker. Try it in Rivet Files' Preferences, under System.

## The Plugins view: plugins for Rivet Notes, Edit and Files.

# The Plugins view: the line at its top.
plugins-lead = Plugins add to Rivet Notes, Edit and Files. One install reaches every app a plugin adds to, and each is off until you turn it on.
plugins-looking = Reading the plugin list…
plugins-here = Installed
plugins-none-here = No plugins yet
plugins-in-list = In the plugin list
plugins-list-unread = The plugin list shows here once it's read
plugins-all-here = Every plugin in the list is installed
# The line at the bottom of the Plugins view.
plugins-foot = Rivetsoft reviews every plugin and update before it's listed. A plugin that's on runs as you.
# Under a plugin the plugin list took back. $reason is the list's own sentence, in English.
plugin-revoked = Turned off by the plugin list: { $reason }
# Under a plugin that can't run here. $what is a program, such as Python 3.
plugin-needs = Needs { $what }
# Under a plugin an app comes with. $app is the app's short name: Notes, Edit or Files.
plugin-came-with = Comes with Rivet { $app }
# Under a plugin: who made it and its version.
plugin-by-version = { $author } · { $version }
plugin-by = { $author }
plugin-install = Install
plugin-remove = Remove
# A button. $version is the plugin's new version.
plugin-update = Update to { $version }
# After Update. $name is the plugin's name.
plugin-updated = { $name } is updated to { $version }.
plugin-installed = { $name } is installed. Turn it on to use it.
plugin-installed-on = { $name } is installed and on, as it was before you removed it.
plugin-removed = { $name } is removed.

## The Doctor view.

doctor-looking = Looking at what the apps use…
doctor-all-here = Everything the installed apps use is here
# The headline when pieces are missing: "2 pieces missing". A piece is a program or library an app uses.
doctor-missing = { $count ->
    [one] { $count } piece missing
   *[other] { $count } pieces missing
}
doctor-to-fix = { $count ->
    [one] { $count } thing to fix
   *[other] { $count } things to fix
}
# Both at once: "2 pieces missing, 1 thing to fix". $missing is from doctor-missing and $problems from doctor-to-fix.
doctor-missing-to-fix = { $missing }, { $problems }
doctor-line-missing = The apps work without them. Installing one adds what it lists below.
doctor-line-problems = Each one below says what to do.
doctor-line-fine = Installing more apps adds what they use to this page.
# Above one command that installs every missing piece.
doctor-all-command = All of them in one command
doctor-unknown-system = Rivet doesn't know this system's package manager, so each piece is named for you to install.
# Buttons that fix a problem.
doctor-install-again = Install Again
doctor-add-to-login = Add to Login Screen
doctor-use-installed = Use the Installed One
# Makes Rivet Files the file picker again.
doctor-set-up-again = Set Up Again
# Tooltip of the Copy button beside a command.
doctor-copy-tip = Paste it into a terminal: it asks for your password there

## Settings: the pages down the sidebar, and the line under each page's title.

page-updates = Updates
# The page about the folder programs are installed in.
page-apps = Where apps go
page-accounts = Online Accounts
page-updates-about = Which versions you get, and when Manager looks for them
page-appearance-about = How Rivet Manager looks
page-apps-about = Where the apps you install are kept
page-accounts-about = Accounts Rivetsoft's apps can use
page-tools-about = What AI assistants can do with Rivetsoft's apps
page-keyboard-about = Keys and what they do

## Settings: Updates.

# A card's heading.
settings-tray = Tray
settings-keep-in-tray = Keep Rivet Manager in the tray
settings-tray-hint = It starts when you sign in and shows a dot when updates are ready.
settings-notify = Send a notification when updates are ready
# Before a drop-down with how often: "Look for updates every 6 hours".
settings-look-for = Look for updates
# The drop-down's choices.
settings-only-at-sign-in = only when I sign in
settings-every-day = every day
settings-every-hours = every { $count } hours
# A card's heading: the channel choice (Stable, Alpha, Edge).
settings-versions = Versions
channel-stable = Stable
channel-alpha = Alpha
channel-edge = Edge
channel-stable-hint = Apps with no stable version yet get their alpha versions.
channel-alpha-hint = Alpha versions of every app, as soon as they're out.
channel-edge-hint = Each app's newest code, built every night. It can break.

## Settings: Where apps go.

settings-programs = Programs
# $folder is a folder such as "~/.local/bin".
settings-programs-go = Programs go in { $folder }, and each app is added to your app launcher.
settings-not-on-path = Open them from the launcher: a terminal doesn't look in that folder.
settings-others-left = Apps installed some other way, such as a package or Flatpak, are left to that.

## Settings: About.

about-line = Installs and updates Rivetsoft's apps.
about-intro = Show the Introduction
about-releases = Open the Releases Page

## The introduction, shown the first time the window opens. Rivet, the mascot, says hello and shows
## the app in five short steps. Each heading has room for about 32 characters, each body for about 160.

# Rivet is the mascot's name and the name of the apps. Keep it a friendly hello in his own voice.
intro-welcome-heading = Hello, I'm Rivet
intro-welcome-body = Rivet Manager installs Rivetsoft's apps and keeps them up to date. Here's the short tour.
intro-files-heading = Install and update
# Install and Update are buttons on the Apps page; use their words.
intro-files-body = Pick an app on the Apps page and choose Install. When a new version is out, Update shows on its card, and the tray icon lets you know.
# The Doctor is the page that lists what's missing, like a doctor's checkup.
intro-docs-heading = Ask the Doctor
intro-docs-body = Some apps do more with a program or two from your system. The Doctor page lists what's missing and the command that adds it.
# Burrow Bubble is a product name; keep it.
intro-island-heading = Burrow Bubble, if you want it
intro-island-body = Burrow Bubble is a server you host yourself, so your apps stay the same on every computer. Every app works without it.
intro-hello-heading = Find it all later
# "Show the Introduction" is a button in Settings; use its words.
intro-hello-body = Settings has the tray, updates and the look. This tour waits there too, under Show the Introduction.
intro-skip = Skip
intro-back = Back
intro-next = Next
intro-get-started = Get Started

## The Burrow Bubble view.

cloud-why = Burrow Bubble is a server you host yourself. Pair this computer with it to keep your apps the same on every device.
cloud-looking = Looking for the apps that sync…
# A card's heading.
cloud-apps = Apps
cloud-install-to-sync = Install Notes, Calendar, Bookmarks, Edit or Terminal on the Apps page to sync them.
# $app is an app's short name, such as "Notes".
cloud-update-app = Update { $app } and open it once to turn this on or off here.
cloud-sync-settings = Sync settings
cloud-sync-settings-hint = Its look, fonts and keys. Turning it on takes the settings already on the server.
cloud-switches-too = Each app has these switches too. An app that's open takes a change at its next sync.
cloud-checking = Checking the server…
cloud-connected = Connected.
# $person is the name the server knows this person by.
cloud-connected-as = Connected as { $person }.
# Follows the words saying Burrow Bubble can't be reached. $unreachable is those words.
cloud-unreachable = { $unreachable } Apps send their changes when it's back.
cloud-check-again = Check Again

## The tray icon: its tooltip, its menu and its notifications.

tray-looking = Looking for updates…
tray-check-failed = Couldn't look for updates: { $error }
tray-up-to-date = Rivetsoft's apps are up to date
# $apps is the update, such as "Rivet Files 0.7.0".
tray-one-ready = An update is ready: { $apps }
# $apps is a list such as "Rivet Files 0.7.0, Rivet Notes 0.2.0".
tray-many-ready = { $count } updates are ready: { $apps }
tray-install-one = Install the Update
tray-install-many = Install { $count } Updates
tray-looking-menu = Looking for Updates…
tray-check = Check for Updates
tray-open = Open Rivet Manager
tray-quit = Quit
# While installing. $app is the app's name.
tray-updating = Updating { $app }…
# A notification's title after updates installed.
notify-updated = Updated
notify-apps-updated = { $count } apps updated
notify-some-failed = Some updates didn't install
notify-one-update = An update for a Rivetsoft app
notify-many-updates = { $count } updates for Rivetsoft's apps
# The notification's button.
notify-open = Open

## The command line: rivet-manager --help. Keep the commands and options as they are; the
## descriptions are lined up after them by the program.

help-title = Rivet Manager: install and update Rivetsoft's apps, with a tray icon for what's new
help-usage = Usage:
help-open = Open the window (and the tray, when it's on)
help-tray =
    Only the tray icon: it looks for updates when it starts
    and every few hours, and opens the window when clicked
help-check = Look for updates and list them (exits 2 when there are some)
help-list = Every app, with what's installed and what's released
# APP stays as it is: it stands for an app's name.
help-install = Install or update apps by name (files, notes, edit, …)
help-update = Install every update
help-remove = Remove apps it installed (their settings and files stay)
help-remove-welcome = Remove a Rivet Welcome still here from before the rename
help-desktop-entry = Add Rivet Manager to the app launcher (for this user)
help-help = This help
help-version = The version
help-old-name = rivet-welcome, its name before it was Rivet Manager, runs it too.
# $url is the releases page's address.
help-where =
    Apps are installed for you alone (no password): programs in ~/.local/bin, and the apps in
    your launcher, from the archives on { $url }.

## The command line: what the commands print. $app is an app's name.

cli-not-released = not released
cli-no-download = no download for this system
# Marks in rivet-manager list, after a line's versions.
cli-mark-update = ← update
cli-mark-update-kept = ← update, kept at this version
cli-mark-kept = kept at this version
# $path is the program's path.
cli-running-from = { $version } (running from { $path })
# $origin is where it came from, such as "from Flatpak".
cli-from = { $version } ({ $origin }: { $path })
# One line of rivet-manager list. $id and $title are already padded with spaces to line up;
# keep "installed" and "released" short.
cli-list-line = { $id } { $title } installed { $have } released { $out }{ $mark }
cli-up-to-date = Rivetsoft's apps are up to date.
# $name is what was typed.
cli-no-app = rivet-manager: no app called { $name } (see rivet-manager list)
cli-nothing-to-update = Nothing to update.
# $why is a clause in lower case, such as "it came from Flatpak, so update it there".
cli-not-updated-here = { $app }: not updated here, { $why }
cli-kept-waits = { $app } is kept at { $version }, so its update waits.
cli-not-released-yet = { $app }: not released yet
cli-no-download-build = { $app }: no download for this system (build it from source with rivet-tui build)
cli-already-installed = { $app } { $version } is already installed.
cli-installing = Installing { $app } { $version }…
cli-installed = Installed { $app } { $version }.
cli-remove-which = rivet-manager: remove which app? (see rivet-manager list)
cli-install-which = rivet-manager: install which app? (see rivet-manager list)
# $folder is where the programs are.
cli-not-installed-here = { $app }: not installed here (in { $folder })
cli-removed = Removed { $app }.
# $path is the launcher entry's file.
cli-added = Added { $path }
cli-no-welcome = There's no Rivet Welcome here to remove.
cli-welcome-removed = Removed Rivet Welcome. Its settings are Rivet Manager's now.
cli-unknown-option = rivet-manager: unknown option { $option } (see --help)
cli-already-open = Rivet Manager is already open.
cli-window-failed = rivet-manager: couldn't open the window: { $error }
cli-tray-running = Rivet Manager's tray is already running.
cli-tray-off = rivet-manager: the tray is turned off (in the window's Settings)
cli-no-tray = rivet-manager: no tray to show the icon in yet (it appears when the panel starts)

## Errors from setting up the launcher entry and the tray's sign-in entry. Clauses in lower case, after "rivet-manager: ".

error-no-program = couldn't find this program
# $path is a file; $error is the system's reason.
error-settings = couldn't save the settings: { $error }
error-write = couldn't write { $path }: { $error }
error-remove = couldn't remove { $path }: { $error }
error-make = couldn't make { $path }: { $error }

## The AI Tools page: what AI assistants can do through rivet-tui, one row per tool.

tool-list_apps = List Rivetsoft's apps
tool-list_apps-about = Each of Rivetsoft's apps, with what is installed and the version each channel (stable, alpha, edge) offers, and which have updates.
tool-app_status = One app's status
tool-app_status-about = One Rivetsoft app: what is installed and where, its channel, what each channel offers and whether there is an update.
tool-install_app = Install an app
tool-install_app-about = Install a Rivetsoft app from its release, or update it if it is installed.
tool-update_apps = Install updates
tool-update_apps-about = Install the updates of one Rivetsoft app, or of every app when app is left out.
tool-pin_app = Keep an app at a version
tool-pin_app-about = Keep a Rivetsoft app at the version it has, or at version (installed first when it isn't the one here), so updates leave it alone; with unpin: true, let it update again.
tool-remove_app = Remove an app
tool-remove_app-about = Remove a Rivetsoft app this computer's user installed: its program, launcher entry and icons.
tool-doctor = Check this computer
tool-doctor-about = For each installed Rivetsoft app, the programs and libraries it does without here (such as libmpv for Rivet Cinema) and what each adds, plus PATH, the login screen, the file picker and the tray, each with the install command for this system or what to do.
tool-list_plugins = List plugins
tool-list_plugins-about = The plugins for Rivet Notes, Rivet Edit and Rivet Files: the ones installed or that come with an app, and the ones in the plugin list, with the apps each adds to, its version, whether it is on and whether there is an update.
tool-install_plugin = Install a plugin
tool-install_plugin-about = Install a plugin from the plugin list, or update it if it is installed. It stays off until turned on.
tool-turn_plugin = Turn a plugin on or off
tool-turn_plugin-about = Turn an installed plugin on or off, in every app it adds to.
tool-remove_plugin = Remove a plugin
tool-remove_plugin-about = Remove a plugin the person installed. Its settings stay.

## Keyboard page groups of Rivet Manager's own.

group-help = Help

## Building from source: compiling an app on this computer instead of downloading it.

# In a card's "…" menu. Opens a question listing what a build needs.
card-build-source = Build from Source…
# In a card's "…" menu, for an app that is being built from source.
card-download-instead = Download Instead
# The line under an app's description, for an app set to build from source. Keep it short.
card-builds = Builds from source
# A button on a card while it builds: shows the build's progress and output. Keep it short.
card-show-build = Show
# Under a card after choosing Download Instead. $app is the app's name.
note-downloads = From its next update, { $app } is downloaded
note-build-failed = Couldn't build { $app }: { $error }
note-build-stopped = The { $app } build is stopped

# The question before a build, and the heading of its progress page.
build-title = Build { $app } from Source
# Under the question's title. $version is the version, such as "0.7.0".
build-line = Version { $version } compiles on this computer. It can take a while.
build-looking = Checking what's needed…
# In the list of what a build needs. $version is the oldest Rust that works, such as "1.88".
build-need-rust = Rust { $version } or newer
build-need-compiler = C compiler
# At the right of each thing the build needs.
build-found = Found
build-missing = Missing
# A button beside a command to install something missing.
build-copy = Copy
# A checkbox in the question.
build-keep = Build updates from source too
# The button that starts the build.
build-start = Build
# Under the progress page's heading. $version is the version, $time is time so far such as "2:05",
# $count is how many crates (Rust's packages) compile at once.
build-meta = { $count ->
    [one] Version { $version } · { $time } · one crate at a time
   *[other] Version { $version } · { $time } · { $count } crates at a time
}
build-back = Back to Apps
build-stop = Cancel Build
build-done = { $app } { $version } is built and installed
build-stopped = Build stopped. What was compiled is kept for next time.
build-couldnt = Couldn't build { $app }
build-again = Try Again
build-log = Open Log
# Asked when the window is closed while something builds.
build-close-title = Stop the Build and Close?
build-close-line = Closing Rivet Manager stops the build.
build-close-yes = Stop and Close
build-close-no = Keep Building
# Asked when the window is closed while apps are installing or updating. An install can't stop halfway, so the window stays until they're done and then closes.
install-close-title = Close When It's Done?
install-close-line = Rivet Manager is still installing or updating apps. It closes once they're done.
install-close-yes = Close When Done
install-close-no = Keep Open
# The same, while only the system's own update is running.
system-close-title = Close When the Update Is Done?
system-close-line = The system update is still running. Rivet Manager closes once it's done.
system-close-yes = Close When Done
system-close-no = Keep Open

# Settings: a card's heading, its checkbox and the line under it.
settings-source = Building
settings-build-source = Build apps from source
settings-build-hint = Takes longer than downloading, and needs Rust, a C compiler and git.
# On the Building card. $size is how much disk space the source and compiled files take, such as "2.1 GB".
settings-build-files = Build files take { $size }
# A button beside settings-build-files that deletes those files. Installed apps stay.
settings-build-remove = Remove
# The tray's menu and tooltip while it builds an update.
tray-building = Building { $app }…

## System updates: the System view (on Rivet Mixtape, or where the person turned it on), its card
## on Settings, Updates, and the tray's row and notification. The engine's own words (progress,
## errors, the restart and snapshot lines) are in rivet-install's catalog.

# A view's name in the toolbar, beside Apps, Plugins and Doctor.
view-system = System
# Buttons on the System view.
system-update = Update Now
system-check-again = Check Again
# Shown after an update when the computer should restart; restarts it.
system-restart = Restart Now
# The System view's headline after an update.
system-updated = The system is updated.
system-looking = Looking for system updates…
# Under the headline. $system is the system's name, like "CachyOS"; $ago is from ago-*, like "3 minutes ago".
system-on-checked = { $system }, checked { $ago }
# $error is one of rivet-install's system-* clauses.
system-check-failed = Couldn't look for system updates: { $error }.
# The packages were listed but Flatpak couldn't be asked. $error is Flatpak's own text.
system-flatpak-check-failed = Couldn't look for Flatpak updates: { $error }
# A card's heading on Settings, Updates.
settings-system = System updates
# $updater is another program's name, like "GNOME Software" or "Discover".
settings-system-other = { $updater } updates this system.
# A button.
settings-system-open = Open { $updater }
settings-system-open-failed = Couldn't open { $updater }: { $error }
# A checkbox.
settings-system-on = Update the system from Rivet Manager
# Hints under the checkbox, one for each kind of system.
settings-system-mixtape = One update covers the system's packages, the Rivet desktop and Flatpak apps.
# $program is PackageKit or pkg.
settings-system-through = Updates go through { $program }, and Flatpak apps update with them.
settings-system-needs-packagekit = Needs PackageKit, which isn't installed here.
settings-system-image = This system updates as a whole image, so Rivet Manager leaves updates to it.
# On a live session started from an installer's USB stick.
settings-system-live = A live session isn't updated. System updates start once it's installed.
# The tray's tooltip. $summary is rivet-install's system-summary line, like "12 updates, 240 MB to download".
tray-system-ready = System updates are ready: { $summary }
# A row in the tray's menu; opens the System view.
tray-system-update = Update the System…
# A notification's title; its body is the summary line.
notify-system = System updates are ready
# A button on that notification; opens Rivet Manager and starts the update.
notify-system-update = Update
# rivet-manager --help.
help-system = Open the window on its System view
settings-in-shell = Updates are set in Rivet Shell’s Settings.
settings-in-shell-open = Open Settings
