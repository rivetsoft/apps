### Words about plugins (crates/rivet-ext), shown by every app with plugins: the Plugins page of
### Preferences and what goes wrong running a plugin. English is the source.

## The Plugins page in Preferences

# The heading over the list of plugins.
installed = Installed
# When no plugin adds anything to this app. $app is the app's name, such as Rivet Notes.
no-plugins = No plugins for { $app } yet
# Under a plugin that can't run yet. $what is a program it needs, such as Python 3.
needs = Needs { $what }
# A small tag beside a plugin that may change the open file or note.
tag-changes = Changes
# A small tag beside a plugin that may read the open file or note.
tag-reads = Reads
# A small tag beside a plugin that may use the internet.
tag-network = Network
# A small tag beside a plugin the person allowed to run without a sandbox, where there is none.
tag-no-sandbox = No Sandbox
# A plugin's hint, while it's on but waits: no sandbox (bubblewrap or Landlock) works on this computer.
no-sandbox-hint = No sandbox here: install bubblewrap, or run it without one
# The button under that hint, which lets it run without a sandbox until it is turned off.
run-unsandboxed = Run Without a Sandbox
# At the foot of the page. $path is a folder, such as ~/.local/share/rivet-plugins.
plugins-go-in = Plugins go in { $path }
# What a plugin needs, after "Needs" (needs), when it was written for a newer version of the app.
newer-app = a newer version of this app

## Problems running a plugin, shown in the status bar

plugin-off = That plugin is off
# $name is the plugin's name, such as Readability.
keeps-stopping = { $name } keeps stopping, so it's paused for a minute
plugin-api-newer = { $name } needs a newer version of this app
plugin-api-mismatch = { $name } doesn't work with this version of the app
plugin-stopped = The plugin stopped
# $seconds is a whole number.
plugin-too-long = { $seconds ->
    [one] The plugin took longer than { $seconds } second
   *[other] The plugin took longer than { $seconds } seconds
}
plugin-no-program = The plugin has no program
# Error from the plugin itself, when it doesn't say why.
plugin-failed = The plugin couldn't do that
# $program is a program's name, such as python3 or rustfmt.
not-installed = { $program } isn't installed
# $program is a program's name. $error is the system's reason, in English.
cant-start = Couldn't start { $program }: { $error }
# When the app can't send to or read from the plugin's program.
no-pipe = Couldn't talk to the plugin

## Problems running a formatter (Rivet Edit's Format Document)

formatter-cant-start = Couldn't start the formatter
formatter-no-program = The formatter has no program
# $program is the formatter's name, such as rustfmt. $seconds is a whole number.
formatter-too-long = { $seconds ->
    [one] { $program } took longer than { $seconds } second
   *[other] { $program } took longer than { $seconds } seconds
}
# $program is the formatter's name.
cant-format = { $program } couldn't format this file
# $program is the formatter's name. $why is its own message, in its own words.
formatter-said = { $program }: { $why }
# $program is the formatter's name.
not-text = { $program } printed something that isn't text

## Installing plugins from the plugin list (Rivet Shell's Settings and rivet-shell plugin, Rivet
## Manager's Plugins view, rivet-tui plugin). Some are shown after "Couldn't install X:" and so
## start in lowercase, as Rivet Shell's always have.

# Under a plugin that was taken back from the list. $reason is the list's own sentence, in English.
revoked-hint = Turned off by the plugin list: { $reason }
list-unreadable = the plugin list isn't readable just now
revoked-unreadable = the list of revoked plugins isn't readable just now
# $path is a file. $error is the system's reason, in English.
cant-read = couldn't read { $path }: { $error }
no-list = Couldn't get the plugin list. Check your connection and try again.
# $name is the plugin's name. $app is the one app the list is for, such as Rivet Shell.
no-release = { $name } has no release for this version of { $app }.
# $name is the plugin's name.
no-release-apps = { $name } has no release for Rivetsoft's apps yet.
not-matching = The download doesn't match the plugin list, so nothing was installed. Try again later.
# $source is what was typed: a file, a folder or an address.
not-a-source = { $source } isn't a file, a folder or an address
download-failed = The download failed. Check your connection and try again.
# curl is a program's name.
install-curl = Install curl to download plugins.
# $program is a program's name, such as tar. $error is the system's reason, in English.
cant-run = couldn't run { $program }: { $error }
not-a-plugin = That file isn't a plugin: it should be a .tar.gz with a plugin.conf in it.
# $id is the name it would be installed as.
bad-id = "{ $id }" can't be a plugin's folder name: use small letters, digits and dashes.
no-conf = That folder has no plugin.conf in it.
# $name is the plugin's name. $app is an app's name, such as Rivet Notes.
needs-newer = { $name } needs a newer version of { $app }.
adds-nothing = Its plugin.conf doesn't add anything to the apps, so it can't be installed.
link-outside = That plugin has a link to somewhere outside its own folder, so it wasn't installed.
not-a-file = That plugin has something in it that isn't a file or a folder, so it wasn't installed.
# $path is a folder. $error is the system's reason, in English.
cant-make = couldn't make { $path }: { $error }
cant-replace = couldn't replace { $path }: { $error }
cant-place = couldn't put the plugin in { $path }: { $error }
cant-copy = couldn't copy { $path }: { $error }
cant-remove = couldn't remove { $path }: { $error }
# $id is the plugin's id, as typed.
not-here = no plugin called { $id } is installed

## Get Plugins, the second tab of the Plugins page: the plugins in the list for this app

# The tab beside Installed.
get-plugins = Get Plugins
# The heading over the list. $app is the app's name, such as Rivet Notes.
get-for = Plugins for { $app }
# While the list is being read.
getting-list = Getting the plugin list…
# When the list has no plugin for this app. $app is the app's name.
none-listed = No plugins listed for { $app } yet
# The button under a list that couldn't be read.
try-again = Try Again
# The button that installs a plugin.
install = Install
# In place of that button while it installs.
installing = Installing…
# The button beside an installed plugin with a newer version. $version is that version, such as 1.2.0.
update-to = Update to { $version }
# Beside a plugin that is already installed.
is-installed = Installed
# A small tag beside one of Rivetsoft's own plugins.
tag-official = Official
# Under a plugin's description. $version is its version, $author who made it.
get-by = Version { $version } by { $author }
# After that, when it adds to other apps too. $apps is their names, such as Rivet Edit.
get-also-for = Also for { $apps }
# A link to where the plugin's source can be read.
get-source = Source
# Under a plugin that couldn't be installed. $name is its name, $why a sentence saying why.
couldnt-install = Couldn't install { $name }: { $why }
# At the foot of the tab.
get-foot = A plugin you install stays off until you turn it on under Installed.
