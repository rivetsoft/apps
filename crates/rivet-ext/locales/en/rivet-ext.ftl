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
# At the foot of the page. $path is a folder, such as ~/.local/share/rivet-plugins.
plugins-go-in = Plugins go in { $path }
# What a plugin needs, after "Needs" (needs), when it was written for a newer version of the app.
newer-app = a newer version of this app

## Problems running a plugin, shown in the status bar

plugin-off = That plugin is off
# $name is the plugin's name, such as Readability.
keeps-stopping = { $name } keeps stopping, so it's paused for a minute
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
