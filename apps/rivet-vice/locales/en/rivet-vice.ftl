### Rivet Vice, the archive manager (apps/rivet-vice). "Archive" is a zip, tar or 7z file holding other files. English is the source.

## The command line: rivet-vice --help, and what it prints. Keep the command, its options and ARCHIVE, FILE, FOLDER as they are; the descriptions are lined up after them by the program.

# The first line of --help.
help-title = Rivet Vice: open archives, extract from them and make new ones
help-usage = Usage:
help-desktop-entry = Add Rivet Vice to the app launcher (for this user)
help-help = This help
help-version = The version
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }
help-open-empty = Open with no archive: open one, or drop files in
help-open-archive = Open an archive and show what is in it
help-open-files = Open ready to compress them
help-extract-here = Extract each archive beside itself, with no window
# Keep FOLDER.
help-extract-to = Extract each archive into FOLDER, with no window
# Indented under the two extract commands. Keep --no-limit out of the words.
help-no-limit = With either, extract an archive however large it unpacks
# Two lines.
help-compress =
    Make one archive of the files, beside the first of
    them, with no window, and print where it is
# The last lines of --help.
help-names =
    An archive with one thing at its top is extracted as that thing; one with several gets a
    folder named after the archive. Nothing already there is written over: a name that is
    taken gets a number after it.

## Errors on the command line, after "rivet-vice: ". Clauses in lower case. $error is the system's reason.

error-no-program = couldn't find this program: { $error }
# $path is a file.
error-write = couldn't write { $path }: { $error }
# $option is what was typed.
error-unknown-option = unknown option { $option } (see --help)
error-window = couldn't open the window: { $error }
error-settings = couldn't save the settings: { $error }
error-nothing-named = nothing was named (see --help)
# $kind is an archive kind, such as ".7z".
error-no-tool = the tool that makes { $kind } archives isn't installed
# $path is what was named.
error-no-file = { $path }: there is no such file
error-extract-to = --extract-to takes a folder
# $path is the archive, $size a size such as 10 GB, $files a number. Keep --no-limit.
error-past-limit = { $path }: it unpacks to more than { $size } or { $files } files, so it wasn't extracted. Add --no-limit to extract it anyway.
# Keep the kinds as they are.
error-format = --format takes zip, tar.gz, tar.xz, tar.zst or 7z

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = File
menu-edit = Edit
menu-view = View
menu-help = Help
# The toolbar button that opens the menus when the menu bar is hidden (its tooltip, and for screen readers).
menu-button = Menu
menu-go = Go
# A submenu, and a toolbar button.
menu-sort = Sort
sort-name = By Name
sort-size = By Size
sort-type = By Type
sort-changed = By Modification Date
sort-reversed = Reversed Order
# The right-click menu on a folder.
menu-open = Open
# The right-click menu on one item.
menu-extract = Extract…
# The right-click menu with several selected.
menu-extract-many = { $count ->
    [one] Extract { $count } Item…
   *[other] Extract { $count } Items…
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Open Archive…
action-compress_files = Compress Files…
action-compress_folder = Compress a Folder…
# Adds files to the archive that is open.
action-add_files = Add Files…
action-extract_all = Extract All…
action-extract_selected = Extract Selected…
# Opens the folder in Rivet Files.
action-show_in_files = Show in Files
action-clear_selection = Clear Selection
# Shows or hides the menu bar.
action-menu_bar = Show Menu Bar
action-up = Up a Folder
action-about = About Rivet Vice
# A card on the Keyboard page: the Help menu's actions.
group-help = Help

## Keyboard page: keys that can't be changed. Keep "click" in the keys as your language says it.

key-close-find = Close find
key-add-to-the-selection = Add to the selection
# Selects every item between the last one clicked and this one.
key-select-a-run = Select a run
key-open-a-folder = Open a folder
keys-ctrl-click = Ctrl+click
keys-shift-click = Shift+click

## The toolbar.

# The toolbar, for screen readers.
toolbar-name = Toolbar
tip-up = Up a folder
tip-open = Open an archive
# A button with a label; it opens a menu.
toolbar-new = New
tip-new = New archive
# The Add button's tooltip with no archive open.
tip-add-closed = Open an archive to add to it
# $place is the archive's or folder's name.
tip-add = Add files to { $place } (or drop them here)
# $kind is the archive's kind, such as ".rar". Vice is short for Rivet Vice.
tip-add-cant = Vice can't add to { $kind } archives yet: zip, 7z and tar only
# A button with a label. About 8 characters.
toolbar-extract = Extract
tip-extract = Extract everything
# A button with a label beside Extract: extract only the selected items. About 8 characters.
toolbar-some = Some
tip-some-none = Select items to extract only those
tip-some = { $count ->
    [one] Extract the { $count } item selected
   *[other] Extract the { $count } items selected
}
tip-find = Find in this archive
# The search box's hint.
find-hint = Find in this archive
# Where the folder path shows, with nothing open.
no-archive = No archive open

## The list of what is in the archive.

# While the archive is read.
reading = Reading the archive…
# Column headings. Narrow.
column-name = Name
column-size = Size
column-type = Type
# While finding: the folder each item is in.
column-folder = Folder
column-changed = Date Modified
# $find is what was typed.
list-no-match = Nothing in this archive matches “{ $find }”
list-type-to-find = Type to find names anywhere in this archive
list-empty-folder = This folder is empty
# The list, for screen readers.
list-name = Archive contents
# What screen readers say about a folder. $files is how many files are in it.
row-folder = { $files ->
    [one] Folder, { $files } file
   *[other] Folder, { $files } files
}
# About a file: $size like "2.4 MB", $date when it changed.
row-file = { $size }, { $date }
# A folder's size column: how many files are in it.
files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}

## With nothing open.

welcome-title = Open an archive or drop one here
welcome-line = Drop other files or a folder to make a new archive.
# A button.
welcome-open = Open Archive…

## Dropping files on the window.

# $place is the archive's or folder's name.
drop-add = Drop to add to { $place }
# $archive is the archive's file name.
drop-add-line = Nothing in { $archive } is written over.
drop-open = Drop to open or make an archive
# $archive is the open archive's file name.
drop-cant-add = Vice can't add to { $archive }, so other files become a new archive.
drop-open-line = An archive opens; other files become a new one.

## The status bar along the bottom.

# $size is like "2.4 MB".
status-selected = { $files ->
    [one] { $files } file selected, { $size }
   *[other] { $files } files selected, { $size }
}
# While finding.
status-found = { $count ->
    [one] { $count } item found
   *[other] { $count } items found
}
# How much the archive holds; $size is how big it is once extracted.
status-total = { $files ->
    [one] { $files } file, { $size } unpacked
   *[other] { $files } files, { $size } unpacked
}
# A button beside work under way.
status-stop = Stop
# A button after something was made: opens its folder in Rivet Files.
show-in-files = Show in Files

## Work under way, and what happened. $name is an archive's file name; $place a folder; $error the archive tool's own words.

work-extracting-from = Extracting from { $name }…
work-extracting = Extracting { $name }…
work-adding = Adding to { $name }…
work-making = Making { $name }…
said-extracted-some = { $count ->
    [one] Extracted { $count } item into { $place }.
   *[other] Extracted { $count } items into { $place }.
}
# $place is what was made.
said-extracted = Extracted to { $place }.
# $place is the archive's or folder's name.
said-added = { $count ->
    [one] Added { $count } item to { $place }.
   *[other] Added { $count } items to { $place }.
}
# $place is the archive made.
said-made = Made { $place }.
said-stopped = Stopped.
error-extract = Couldn't extract.
error-add = Couldn't add to the archive.
error-make = Couldn't make the archive.
error-open = Couldn't open { $name }.

## The file picker's titles.

picker-archive = Open an Archive
picker-extract = Extract Into
picker-folder = Folder to Compress
picker-files = Files to Compress
picker-add = Add to the Archive

## New Archive: the window that names a new archive and picks its kind.

making-title = New Archive
making-button = Make Archive
# $name is the file or folder being compressed, or how many, from the items message ("3 items").
making-line-one = Compress { $name }
# The name box, for screen readers.
making-name = Archive name
# A count of files and folders, also put into making-line-one.
items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}

## Preferences.

# The line under the Appearance page's title.
prefs-appearance-about = Colors, style and text size
# The line under the Keyboard page's title.
prefs-keyboard-about = Keys and what they do
prefs-general-about = How Rivet Vice behaves
# A card's heading.
prefs-window = Window
# A checkbox.
prefs-menubar = Show the menu bar
# Under the app's name on the About page.
about-line = Open archives, extract from them and make new ones.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Serve its tools to AI assistants, on standard input and output
prefs-tools-about = What AI assistants can use, and when they ask
tool-list_archive = List what is in an archive
tool-list_archive-about = See the files and folders in an archive, with their unpacked sizes, without extracting anything.
tool-extract = Extract an archive
tool-extract-about = Take everything out of an archive, or only some of it, into a folder.
tool-compress = Make an archive
tool-compress-about = Make a new archive from files and folders, and save it beside the first of them.
