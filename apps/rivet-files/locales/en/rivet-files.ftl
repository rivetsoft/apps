### Rivet Files, the file manager (apps/rivet-files). English is the source.
### A "flash" is a short message that shows in the status bar for a few seconds.

## Preferences pages: the sidebar names, each page's title and the line under it.

prefs-views = Views
prefs-behavior = Behavior
# The page for the menu bar and the toolbar's buttons, in the sidebar.
prefs-menu = Menu
prefs-modules = Modules
prefs-system = System
prefs-plugins = Plugins
# The Menu page's title, at the top of the page.
prefs-menu-title = Menu and toolbar
prefs-appearance-about = How Rivet Files looks: style, colors, icons and fonts
prefs-views-about = How folders show their files
prefs-behavior-about = How clicks, deleting and the keyboard work
prefs-menu-about = Whether the menu bar shows, and the toolbar's buttons
prefs-modules-about = Extra tools you can turn on or off
prefs-system-about = How Rivet Files fits into the desktop and the terminal
prefs-ai-tools-about = What AI assistants can use, and when they ask
prefs-plugins-about = What plugins add to Files, and which are on
prefs-keyboard-about = Keys and what they do

## Messages after an action: short lines in the status bar.

# $name is the file's name.
flash-opening = Opening “{ $name }”…
flash-restore-to-open = Restore the item from the Trash to open it.
# After Cut. $count is how many files and folders were cut.
flash-cut = { $count ->
    [one] Cut { $count } item. Paste to move it.
   *[other] Cut { $count } items. Paste to move them.
}
# After Copy. $count is how many files and folders were copied.
flash-copied = { $count ->
    [one] Copied { $count } item. Paste to copy it.
   *[other] Copied { $count } items. Paste to copy them.
}
# After Undo. $what says what was undone, from the undo-* messages ("Moved 3 items to the Trash").
flash-undo = Undo: { $what }
# After Redo. $what says what was done again, from the undo-* messages.
flash-redo = Redo: { $what }
flash-nothing-to-undo = Nothing to undo
flash-nothing-to-redo = Nothing to redo
# $name is the bookmarked folder's name.
flash-bookmarked = Bookmarked “{ $name }”
# After copying the path of a file or folder.
flash-location-copied = Location copied
# After ejecting a drive. $name is the drive's name.
flash-safe-to-remove = { $name } can be safely removed
# $error is the system's error, in English.
flash-window-failed = Couldn't open a window: { $error }
# Shown once when someone types a letter while Vim keys are on. "Preferences, Behavior" names the page where the setting is.
flash-vim-keys-on = Vim keys are on: press / to search, or turn them off in Preferences, Behavior
flash-menu-bar-hidden = Menu bar hidden.
# $key is the shortcut that shows the menu bar again, such as Ctrl+M.
flash-menu-bar-hidden-key = Menu bar hidden. Press { $key } to bring it back.
# The desktop's colors changed while Rivet Files was open.
flash-desktop-colors = Desktop colors changed. Rivet now uses them.

## Names for new items, before the person renames them.

new-folder-name = Untitled Folder
new-file-name = Untitled Document

## Error windows: a title, and a line saying what happened.

error-open-title = Could not open
error-open-file-title = Could not open file
error-open-edit-title = Could not open Rivet Edit
error-open-diskjockey-title = Couldn't open Rivet Disk Jockey
error-open-longshot-title = Could not open Rivet Long Shot
error-terminal-title = Could not open a terminal
error-eject-title = Could not eject
error-run-title = Could not run
error-undo-rename-title = Can't undo the rename
# $path is the full path of a file or folder.
error-gone = { $path } no longer exists.
# $name is the drive's name.
error-eject = { $name } is busy or you lack permission to unmount it.
# $name is a file's path.
error-already-exists = “{ $name }” already exists.

## Status bar

# Shown in the status bar while Vim keys' visual mode selects files. Vim's own word; usually kept as is.
status-vim-visual = -- VISUAL --

## The menu bar. Menu names are short; the bar is narrow.

menu-file = File
menu-edit = Edit
menu-view = View
menu-go = Go
menu-bookmarks = Bookmarks
menu-help = Help
menu-empty-trash = Empty Trash
# The Edit menu's first item. $what says what will be undone, from the undo-* messages: "Undo Move to Trash (3 items)".
menu-undo-what = Undo { $what }
# $what says what will be done again, from the undo-* messages.
menu-redo-what = Redo { $what }
menu-cut = Cut
menu-copy = Copy
menu-paste = Paste
# Renames several selected files at once.
menu-bulk-rename = Bulk Rename…
# Puts the selected items back from the Trash.
menu-restore = Restore
# Turns picture previews in the file list on or off.
menu-thumbnails = Picture Thumbnails
menu-sort = Sort Items
menu-connect-to-server = Connect to Server…
menu-about = About Rivet Files
menu-leave-zen = Leave Zen Mode
menu-show-menu-bar = Show Menu Bar
# In the toolbar's right-click menu.
menu-customize-toolbar = Customize Toolbar…
menu-reset-toolbar = Reset Toolbar
# In the location bar's right-click menu: type a path instead of clicking folder buttons.
menu-edit-location = Edit Location
menu-open-in-new-tab = Open in New Tab
menu-open = Open
# A bookmark's right-click menu: change the name the sidebar shows.
menu-rename-bookmark = Rename…
menu-remove-bookmark = Remove
menu-unmount = Unmount
menu-open-in-diskjockey = Open in Rivet Disk Jockey

## Sorting, in the View menu and the column headers' menu.

sort-by-name = By Name
sort-by-size = By Size
sort-by-type = By Type
sort-by-modified = By Modification Date
sort-reversed = Reversed Order
sort-folders-first = Folders First

## What an action undoes, after "Undo" or "Redo" in the Edit menu and the status bar.
## $count is the number of items; $name is a file's name.

undo-copy = { $count ->
    [one] Copy
   *[other] Copy ({ $count } items)
}
undo-move = { $count ->
    [one] Move
   *[other] Move ({ $count } items)
}
undo-trash = { $count ->
    [one] Move to Trash
   *[other] Move to Trash ({ $count } items)
}
undo-restore = { $count ->
    [one] Restore
   *[other] Restore ({ $count } items)
}
undo-rename = { $count ->
    [one] Rename
   *[other] Rename ({ $count } items)
}
undo-rename-to = Rename to “{ $name }”
undo-create = Create “{ $name }”

## What an action did, shown in the status bar with an Undo button.
## $count is the number of items; $name is the file's name when there is one.

done-copied = { $count ->
    [one] Copied “{ $name }”.
   *[other] Copied { $count } items.
}
done-moved = { $count ->
    [one] Moved “{ $name }”.
   *[other] Moved { $count } items.
}
done-trashed = { $count ->
    [one] Moved “{ $name }” to the Trash.
   *[other] Moved { $count } items to the Trash.
}
done-restored = { $count ->
    [one] Restored “{ $name }”.
   *[other] Restored { $count } items.
}
done-renamed-many = { $count ->
    [one] Renamed { $count } item.
   *[other] Renamed { $count } items.
}
done-renamed = Renamed to “{ $name }”.

## Window buttons, for screen readers.

window-minimize = Minimize
window-restore = Restore
window-maximize = Maximize
window-close = Close

## Tooltips on the toolbar and status bar buttons.

tip-back = Go back
tip-forward = Go forward
tip-up = Open the parent folder
tip-type-location = Type a location
tip-search = Search
tip-icon-view = Icon view
tip-list-view = List view
tip-compact-view = Compact view
tip-column-view = Column view
tip-show-hidden = Show hidden files
tip-sidebar = Show or hide the sidebar
# Peek is the panel beside the files that previews the selected one. Keep "Peek" as the panel's name.
tip-peek = Show or hide the Peek panel
tip-filters = Filters
# The menu button shown while the menu bar is hidden.
tip-menu = Menu
# $key is the shortcut that shows the menu bar again, such as Ctrl+M.
tip-menu-key = Menu ({ $key } shows the menu bar again)
tip-new-tab = New tab
tip-show-places = Show places
tip-show-tree = Show the folder tree
tip-hide-sidebar = Hide the sidebar (F9)
tip-show-sidebar = Show the sidebar (F9)
tip-hide-peek = Hide the Peek panel (F11)
tip-show-peek = Show the Peek panel (F11)
tip-zoom-out = Zoom out
tip-zoom-in = Zoom in
# Unmounts a drive so it can be unplugged.
tip-eject = Eject

## For screen readers.

a11y-toolbar = Toolbar
a11y-zoom = Zoom
# How full a drive is. $percent is a whole number.
a11y-disk-full = { $percent }% full

## The location bar and search.

location-hint = Type a path, e.g. /home or ~/Documents
error-location-title = Location not found
# $location is what the person typed.
error-location = “{ $location }” does not exist.
# The search box's placeholder.
search-hint = Filter this folder
search-tip = Enter searches the subfolders too
# A button beside the search box.
search-subfolders = Search Subfolders
# The location bar while showing search results. $query is the search, $folder the folder's path.
crumb-search = Search for “{ $query }” in { $folder }

## The status bar at the bottom of the window.

# $count is how many matches were found so far.
status-searching = Searching… { $count } found
# How many items the folder shows.
status-items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
# One folder selected. $count is how many items are in it.
status-folder-selected = { $count ->
    [one] “{ $name }” selected (containing { $count } item)
   *[other] “{ $name }” selected (containing { $count } items)
}
# One file selected. $size is its size, such as "1.2 MB".
status-file-selected = “{ $name }” selected ({ $size })
status-folders-selected = { $count ->
    [one] { $count } folder selected
   *[other] { $count } folders selected
}
# Several files selected. $size is their total size.
status-items-selected = { $count ->
    [one] { $count } item selected ({ $size })
   *[other] { $count } items selected ({ $size })
}
# Folders and files selected together. $folders is the number of folders, $count the number of other items, $size their total size.
status-folders-and-items-selected = { $folders ->
    [one] { $folders } folder selected
   *[other] { $folders } folders selected
}, { $count ->
    [one] { $count } other item selected ({ $size })
   *[other] { $count } other items selected ({ $size })
}
# A copy or move in progress. $verb is from the op-* messages ("Copying"), $name the file being worked on.
status-op = { $verb } “{ $name }”…
# The same with several files. $at is the file's number, $total how many there are.
status-op-count = { $verb } “{ $name }”… ({ $at } of { $total })

## The sidebar.

sidebar-my-computer = My Computer
sidebar-bookmarks = Bookmarks
sidebar-devices = Devices
sidebar-network = Network
# The sidebar's title in Terminal Mode, when it shows places.
sidebar-places = Places
# The sidebar's title in Terminal Mode, when it shows the folder tree.
sidebar-folders = Folders

## Places: names of folders and locations. The user folders (Desktop, Documents…) show their real names when they have one.

place-home = Home
# The whole disk, starting at /.
place-file-system = File System
place-recent = Recent
place-trash = Trash
place-network = Network
place-network-tip = Mounted network shares
place-desktop = Desktop
place-documents = Documents
place-music = Music
place-pictures = Pictures
place-videos = Videos
place-downloads = Downloads
# Only in the Flatpak: the computer's own /usr, /etc and the rest.
place-host-files = Host system files
place-host-files-tip = The computer's own system folders, not the Flatpak's copies

## Buttons used in several windows.

button-create = Create
button-rename = Rename
button-open = Open
button-remove = Remove
button-delete-permanently = Delete Permanently
button-move-to-trash = Move to Trash

## The Compress window: makes an archive (zip, tar…) of the selected items.

compress-title = Compress
# $count is how many items; $name is the item's name when there is one.
compress-what = { $count ->
    [one] Make an archive of “{ $name }”
   *[other] Make an archive of { $count } items
}
compress-name = Archive name
compress-format = Format
# Under an archive format whose program is missing.
compress-not-installed = Not installed on this system

## Rename and New Folder / New Document windows.

rename-title = Rename
new-folder-title = New Folder
new-document-title = New Document
# Under the title. $folder is the name of the folder the new item goes in.
new-in-folder = in “{ $folder }”
# Placeholder in the name field.
new-folder-hint = Folder name
new-file-hint = File name
new-problem-slash = Names can't contain “/”.
# For the names "." and "..".
new-problem-dots = That name is taken by the system.
new-problem-exists = “{ $name }” already exists here.
# Names starting with a dot are hidden files on Linux.
new-hidden-note = Starts with a dot, so it will be hidden.
error-invalid-name-title = Invalid name
error-name-slash = Names cannot contain “/”.
error-name-empty-or-slash = Names cannot be empty or contain “/”.
error-name-used-title = Name already used
error-name-used-folder = “{ $name }” already exists in this folder.
error-rename-title = Couldn’t rename
error-could-not-rename-title = Could not rename
# $error is the system's error, in English.
error-rename = It wasn’t renamed to “{ $name }”: { $error }.
error-create-title = Couldn’t create
error-create = “{ $name }” wasn’t made: { $error }.
error-permissions-title = Could not change permissions
error-file-picker-title = Could not change the file picker
# rivet-files is the command's name; keep it as is.
error-command-title = Couldn't create the rivet-files command

## Confirmations.

empty-trash-title = Empty the Trash?
# $count is how many items are in the Trash.
empty-trash-line = { $count ->
    [one] { $count } item is deleted for good. This can’t be undone.
   *[other] { $count } items are deleted for good. This can’t be undone.
}
# Closing the window while files are still being copied or moved.
close-title = Stop and Close?
close-yes = Stop and Close
close-no = Keep Going
# $action is what's running, from the op-* messages ("Copying").
close-line = { $action } isn’t finished, and closing stops it partway.
bookmark-rename-title = Rename Bookmark
# Placeholder in the bookmark's name field.
bookmark-rename-hint = Name

## The Delete window.

# The title. $count is how many items; $name is the item's name when there is one.
delete-title = { $count ->
    [one] Delete “{ $name }”?
   *[other] Delete { $count } items?
}
# Under the title: what's being deleted and its size. $kind is "folders", "files" or "both"; $folders and $files are counts; $size is from delete-size-at-least or a plain size.
delete-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } folder
       *[other] { $folders } folders
    }
    [files] { $files ->
        [one] { $files } file
       *[other] { $files } files
    }
   *[both] { $folders ->
        [one] { $folders } folder
       *[other] { $folders } folders
    }, { $files ->
        [one] { $files } file
       *[other] { $files } files
    }
} · { $size }
# A size still being counted when the window opened.
delete-size-at-least = at least { $size }
# Under the list of the first few items. $count is how many more there are.
delete-more = …and { $count } more
delete-trash-line = Move to Trash keeps them recoverable. Deleting permanently can’t be undone.
delete-permanent-line = These will be deleted permanently. This can’t be undone.

## The Open With window.

# $count is how many files; $name is the file's name when there is one.
open-with-title = { $count ->
    [one] Open “{ $name }”
   *[other] Open { $count } files
}
open-with-search = Search applications
open-with-none = No matching applications
# A small heading over the apps that open this file type.
open-with-recommended = Recommended
open-with-other = Other applications
# A tag beside the app that opens this file type now.
open-with-default = Default
open-with-remember = Always use for this file type
# A link under the list.
open-with-show-recommended = Show recommended only
open-with-show-all = Show all applications
# $app is an app's name; $kind is the file type's description, such as "PNG image".
flash-default-app = { $app } is now the default for { $kind }

## The Properties window.

props-title = Properties
# Under the name of a folder: its type, how many items, and their size. $kind is the type's description.
props-summary-folder = { $count ->
    [one] { $kind } · { $count } item · { $size }
   *[other] { $kind } · { $count } items · { $size }
}
props-summary-file = { $kind } · { $size }
# The two tabs at the top of Properties. Basic holds the name, kind, size, place and dates;
# Permissions who may read and change it. Use a different word from props-general, a card on the
# Basic tab.
props-basic = Basic
props-permissions = Permissions
# Card titles and row labels. The rows are narrow labels beside values.
# The card on the Basic tab with the name, kind and size, and the same in Peek. Use a different word from props-basic.
props-general = General
props-type = Type
props-contents-label = Contents
props-contents = { $count ->
    [one] { $count } item, { $size }
   *[other] { $count } items, { $size }
}
# While still counting a large folder: there may be more.
props-contents-more = { $count ->
    [one] { $count } item, { $size } or more
   *[other] { $count } items, { $size } or more
}
props-counting = Counting…
props-size = Size
# The exact size, in a tooltip.
props-bytes = { $count ->
    [one] { $count } byte
   *[other] { $count } bytes
}
# For a link: the file it points to.
props-link-to = Link to
props-location = Location
props-dates = Dates
props-modified = Modified
props-created = Created
props-last-opened = Last opened
props-ownership = Ownership
props-owner = Owner
props-group = Group
props-others = Others
props-access = Access
# Column headers over check boxes; keep them short.
props-read = Read
props-write = Write
# For a folder: permission to go into it.
props-open = Open
# For a file: permission to run it as a program.
props-run = Run

## Preferences: Appearance.

prefs-style = Style
prefs-desktop-colors = Desktop colors
prefs-follow-desktop-colors = Follow desktop colors
prefs-no-color-file = No desktop color file found
# matugen is a program that makes colors from the wallpaper; keep its name.
prefs-add-matugen = Add Template to matugen
prefs-add-matugen-tip = Rivetsoft's apps then change color with the wallpaper.
prefs-matugen-failed = Could not update matugen's config: { $error }
prefs-copy-template = Copy Template
prefs-copy-template-tip = Copy the matugen template text
prefs-template-copied = Template copied.
prefs-colors = Colors
prefs-light-or-dark = Light or dark
prefs-follow-system = Follow system
prefs-light = Light
prefs-dark = Dark
prefs-mode = Mode
prefs-mode-standard = Standard
# Terminal Mode dresses the window like a program in a terminal.
prefs-mode-terminal = Terminal
prefs-nerd-font-hint = Install a Nerd Font, or pick one as the monospace font, for terminal-style icons.
prefs-accent = Accent
prefs-icons = Icons
prefs-icon-theme = Icon theme
# The system's choice. $name is the name of a theme or font, such as "Adwaita".
prefs-system-named = System ({ $name })
# Rivet's own icon set.
prefs-rivet-icons = Rivet's own
prefs-rivet-icons-tip = Rivet's icons, in your desktop's colors
prefs-icon-color = Icon color
prefs-typography = Typography
prefs-font = Font
prefs-mono-font = Monospace font
prefs-text-size = Text size
prefs-use-system-size = Use System Size
prefs-window = Window
prefs-title-bar = Title bar
# Title bar drawn by the desktop.
prefs-title-bar-system = System
# Title bar drawn by Rivet Files itself.
prefs-title-bar-app = App
prefs-toolbar = Toolbar
prefs-status-bar = Status bar
prefs-sidebar = Sidebar
prefs-peek-panel = Peek panel
prefs-top = Top
prefs-bottom = Bottom
prefs-left = Left
prefs-right = Right
prefs-off = Off

## Preferences: Views and Behavior.

prefs-folders = Folders
prefs-default-view = Default view
prefs-show-hidden = Show hidden files
prefs-folders-first = Sort folders before files
prefs-show-thumbnails = Show picture thumbnails
prefs-sidebar-icons = Sidebar icons
prefs-small = Small
prefs-medium = Medium
prefs-large = Large
prefs-opening-deleting = Opening and deleting
prefs-single-click = Single click to open items
prefs-confirm-trash = Ask before moving files to the Trash
prefs-keyboard-card = Keyboard
# Keys like the Vim text editor's (j, k, h, l to move).
prefs-vim-keys = Vim keys
prefs-show-keys = Show the Keys
prefs-menu-bar = Menu bar
prefs-show-menu-bar = Show the menu bar

## Preferences: Modules, extra tools that can be turned on or off.

module-bulk-rename = Bulk Rename
module-bulk-rename-about = Rename many items at once. Press F2 with several selected.
module-media = Convert & Resize
module-media-about = Convert pictures, videos and audio, and resize pictures. Uses ffmpeg.
module-media-missing = Needs ffmpeg, which isn't installed. Add it from your distribution's packages.
# Custom Actions are commands the person adds to the right-click menu, each in a file of its own.
module-actions = Custom Actions
module-actions-about = Your own commands in the right-click menu. Each one is its own file.
# $count is how many custom actions there are.
module-actions-count = { $count ->
    [one] { $count } action: your own commands in the right-click menu.
   *[other] { $count } actions: your own commands in the right-click menu.
}
module-actions-folder = Open Actions Folder
module-actions-example = Add an Example
# "Make Executable" is the example action's name.
module-actions-example-tip = A small action to copy and change: Make Executable

## Preferences: System. Each row is a narrow name, a status and buttons.

system-desktop = Desktop
system-launcher = App launcher
system-added = Added
system-not-added = Not added
system-launcher-removed = Removed from the app launcher.
system-update = Update
system-update-tip = Point the launcher at this copy of Rivet
system-launcher-updated = Launcher entry updated.
system-add = Add
system-launcher-added = Rivet is now in your app launcher.
system-default-manager = Default file manager
system-another-app = Another app
# $name is the other app's name.
system-another-app-named = Another app ({ $name })
system-make-default = Make Default
system-default-done = Rivet is now your default file manager.
# The rivet-files command for the terminal.
system-terminal-command = Terminal command
system-this-account = This account
system-everyone = Everyone
system-link = Link
system-linked = Linked
system-by-package = Installed by a package
system-other-copy = Points to another copy
system-not-linked = Not linked
# $path is where the command was.
system-unlinked = Removed { $path }
system-needs-password = Asks for your administrator password
system-no-password = No password needed
# The Open and Save windows other apps show.
system-file-picker = File picker
system-open-save = Open and Save windows
system-stop-rivet = Stop Using Rivet
system-stop-rivet-tip = Puts back the file picker used before
system-use-rivet = Use Rivet
system-use-rivet-tip = Other apps open and save files in Rivet Files
system-crash-reports = Crash reports
system-crash-saved-here = Saved on this computer
system-crash-none = None
system-crash-saved = { $count ->
    [one] { $count } saved
   *[other] { $count } saved
}
system-show-latest = Show Latest
system-open-folder = Open Folder

## Preferences: About.

about-line = Organize and open your files.
# $name is the icon theme's name.
about-icon-theme = Icon theme in use: { $name }

## Quick Actions (Ctrl+Shift+P): a searchable list of commands and options, under small group headings.

# The search field's placeholder.
qa-hint = Type a command or option…
qa-none = No matching commands
# Key hints at the bottom of the list. Keep the key names (Up/Down, Enter, Esc) in English.
qa-footer = Up/Down choose   ·   Enter run   ·   Esc close
qa-group-view = View
qa-group-sort = Sort
qa-group-layout = Layout
qa-group-theme = Theme
qa-group-rivet = Rivet
qa-group-go = Go
qa-group-file = File
qa-group-edit = Edit
qa-group-help = Help
qa-icon-view = Icon View
qa-list-view = List View
qa-compact-view = Compact View
qa-column-view = Column View
qa-show-hidden-files = Show Hidden Files
qa-picture-thumbnails = Picture Thumbnails
qa-sidebar = Sidebar
qa-folder-tree-in-the-sidebar = Folder Tree in the Sidebar
qa-peek = Peek
qa-status-bar = Status Bar
qa-menu-bar = Menu Bar
qa-split-view = Split View
qa-other-pane = Other Pane
qa-zen-mode = Zen Mode
qa-terminal-mode = Terminal Mode
qa-filters = Filters
qa-reload = Reload
qa-zoom-in = Zoom In
qa-zoom-out = Zoom Out
qa-usual-size = Usual Size
qa-reversed-order = Reversed Order
qa-folders-first = Folders First
qa-sidebar-on-the-right = Sidebar on the Right
qa-peek-on-the-left = Peek on the Left
qa-toolbar-at-the-bottom = Toolbar at the Bottom
qa-status-bar-at-the-top = Status Bar at the Top
qa-app-title-bar = App Title Bar
qa-follow-system = Follow System
qa-light = Light
qa-dark = Dark
qa-preferences = Preferences
qa-quick-open = Quick Open
qa-back = Back
qa-forward = Forward
qa-open-parent = Open Parent
qa-home = Home
qa-file-system = File System
qa-recent = Recent
qa-trash = Trash
qa-network = Network
qa-connect-to-server = Connect to Server
qa-type-a-location = Type a Location
qa-search-for-files = Search for Files
qa-create-new-folder = Create New Folder
qa-create-new-document = Create New Document
qa-new-window = New Window
qa-new-tab = New Tab
qa-close-tab = Close Tab
qa-open-in-terminal = Open in Terminal
qa-properties = Properties
qa-add-to-bookmarks = Add to Bookmarks
qa-undo = Undo
qa-redo = Redo
qa-select-all = Select All
qa-copy-location = Copy Location
qa-move-to-trash = Move to Trash
qa-empty-trash = Empty Trash
qa-keyboard-shortcuts = Keyboard Shortcuts
qa-about-rivet-files = About Rivet Files
qa-close-window = Close Window
qa-sort-by-name = Sort by Name
qa-sort-by-size = Sort by Size
qa-sort-by-type = Sort by Type
qa-sort-by-modification-date = Sort by Modification Date
qa-bulk-rename = Bulk Rename
qa-rename = Rename

## The file list.

# For screen readers: said after a folder's name.
a11y-folder = Folder
# For screen readers: the list of files.
a11y-files = Files
# A button above the Trash's list.
trash-restore-selected = Restore Selected Items
empty-cant-open = Can't open this folder
empty-trash = Trash is empty
empty-network = No network locations are mounted
empty-searching = Searching…
empty-search = No matching files
empty-filter = No items match the filter
empty-folder = Folder is empty
# Column headers in the list view. Size and Type are narrow columns; keep them short.
column-name = Name
column-size = Size
column-type = Type
# In the Trash: where an item was before it was deleted.
column-original-location = Original Location
# In the Trash: when it was deleted.
column-deleted = Deleted
# In search results: the folder a match is in.
column-location = Location
column-modified = Date Modified

## The right-click menu on files and folders.

menu-open-in-edit = Open in Rivet Edit
# $app is the name of the app that opens this file type.
menu-open-with-app = Open With { $app }
menu-open-in-longshot = Open in Rivet Long Shot
# Runs a program file.
menu-run = Run
# A submenu listing apps that can open the file.
menu-open-with = Open With
menu-other-app = Other Application…
# Unpacks an archive into the folder it's in.
menu-extract-here = Extract Here
menu-open-in-vice = Open in Rivet Vice
# Converts pictures, videos or audio to another format.
menu-convert = Convert To…
menu-resize = Resize…
menu-compress = Compress…
# In split view: copy the selected items into the folder shown in the other pane.
menu-copy-to-pane = Copy to Other Pane
menu-move-to-pane = Move to Other Pane
menu-paste-into = Paste Into Folder
# In search results and Recent: go to the folder the file is in.
menu-open-containing = Open Containing Folder
# In the Create New Document submenu: a blank file.
menu-empty-document = Empty Document
# A custom action failed. $name is the action's name.
error-run-action-title = Could not run “{ $name }”

## Peek: the panel beside the files with a preview and details of the selected item.
## Row labels in its cards are narrow; keep them short.

peek-title = Peek
peek-nothing = Select an item to see its details
peek-play-video = Play the video
peek-folder = Folder
# Under the name. $kind is the type's description ("PNG image"); $count the items in the folder.
peek-summary-items = { $count ->
    [one] { $kind } · { $count } item
   *[other] { $kind } · { $count } items
}
# $size is a size such as "1.2 MB".
peek-summary-size = { $kind } · { $size }
# A folder's contents: the first line, then $inside from peek-inside on a second line.
peek-contents = { $folders ->
    [one] { $folders } folder
   *[other] { $folders } folders
}, { $files ->
    [one] { $files } file
   *[other] { $files } files
}
{ $inside }
# $count is every item inside, all the way down; $size their total.
peek-inside = { $count ->
    [one] { $count } item inside, { $size }
   *[other] { $count } items inside, { $size }
}
peek-inside-more = { $count ->
    [one] { $count } item inside, { $size } or more
   *[other] { $count } items inside, { $size } or more
}
peek-counting-items = { $count ->
    [one] { $count } item, counting…
   *[other] { $count } items, counting…
}
# The app that opens this file.
peek-opens-with = Opens with
# In the Trash: the folder the item was deleted from.
peek-deleted-from = Deleted from
# Card titles over what the preview found in the file.
peek-picture = Picture
peek-video = Video
peek-audio = Audio
peek-text = Text
peek-document = Document
peek-details = Details
peek-read-write = Read and write
peek-read-only = Read only
peek-write-only = Write only
peek-no-access = No access
peek-owner-can = Owner can
peek-others-can = Others can
# The file's permissions written as letters and digits, such as "rwxr-xr-x (0755)".
peek-mode = Mode
# $mode is the permissions, such as "rwxr-xr-x (0755)", for a file that can run as a program.
peek-mode-runs = { $mode }, runs as a program
# A card title, shown in capitals.
peek-disk = Disk
peek-space-used = Space used
# $free and $total are sizes.
peek-free-of = { $free } free of { $total }
peek-resize = Resize the preview
# What a screen reader calls the edge that makes the sidebar wider or narrower; it says the width as a percent after it.
sidebar-width = Sidebar width
# The same for Peek's edge.
peek-width = Peek width
peek-resize-tip = Drag to resize the preview · double-click to reset
peek-open-folder = Open folder
# The main button. $app is the app's name; when it doesn't fit, the button says Open.
peek-open-with = Open with { $app }
peek-other-app = Open with another application
peek-other-app-tip = Open with another application…
peek-pause = Pause
peek-play = Play
# The video preview plays without sound.
peek-play-muted = Play (muted)
# For screen readers: the video's seek bar.
peek-position = Position
# Dates in Peek. $time is the time of day, such as 2:05 PM or 14:05, as the time locale says.
peek-today = Today, { $time }
peek-yesterday = Yesterday, { $time }
# An older date: "Wed Nov 12, 2026, 11:45 PM" (or "Wed 12 Nov 2026, 23:45" outside the US). $weekday is a short day name; $date a date such as "Nov 12, 2026".
peek-date-time = { $weekday } { $date }, { $time }
# Several items selected.
peek-many-title = { $count ->
    [one] { $count } item selected
   *[other] { $count } items selected
}
# $kind is "folders", "files", "both" or "none"; $folders and $files are counts.
peek-many-summary = { $kind ->
    [folders] { $folders ->
        [one] { $folders } folder
       *[other] { $folders } folders
    }
    [files] { $files ->
        [one] { $files } file
       *[other] { $files } files
    }
    [both] { $folders ->
        [one] { $folders } folder
       *[other] { $folders } folders
    }, { $files ->
        [one] { $files } file
       *[other] { $files } files
    }
   *[none] {""}
}
# The total size when folders are selected too: their sizes aren't counted.
peek-size-files-only = { $size }
    files only
peek-kinds = Kinds
peek-newest = Newest
peek-oldest = Oldest
peek-selection = Selection
# In a file's tooltip in the Trash: where it was and when it was deleted. $folder is a path; $date a date and time.
tip-trash-origin = From: { $folder }
    Deleted: { $date }
# Beside the pointer while dragging files with Ctrl held. $count is how many; $name the file's name when there is one.
drag-copy = { $count ->
    [one] + Copy { $name }
   *[other] + Copy { $count } items
}
# Beside the pointer while dragging files.
drag-move = { $count ->
    [one] Move { $name }
   *[other] Move { $count } items
}

## Zen Mode: the window shows only the files; the toolbar and sidebar slide in from an edge.

# Shown for a few seconds after Zen Mode turns on. $toolbar is the edge the toolbar is at: left, right, top or bottom.
zen-hint = Zen mode · move to the { $toolbar ->
    [left] left
    [right] right
    [top] top
   *[bottom] bottom
} edge for the toolbar
# The same with the sidebar too. $sidebar is its edge.
zen-hint-both = Zen mode · move to the { $toolbar ->
    [left] left
    [right] right
    [top] top
   *[bottom] bottom
} edge for the toolbar, the { $sidebar ->
    [left] left
    [right] right
    [top] top
   *[bottom] bottom
} edge for the sidebar
# Added after the hint. $key is a shortcut such as Ctrl+P.
zen-hint-open = { $key } to open any folder
zen-hint-leave = { $key } to leave

## Quick Open (Ctrl+P): jump to a folder by typing part of its name.

spot-hint = Go to a folder…  (or type a path: / or ~)
spot-none = No matching folders
# Keep the key names (Up/Down, Enter, Tab, Esc) in English.
spot-footer = Up/Down choose   ·   Enter open   ·   Tab fill in   ·   Esc close
# Under Trash in the list.
spot-trash = Deleted items
# Under Recent in the list.
spot-recent = Recently used files

## The Network page and Connect to Server. $server is a server's name.

net-not-ready = Connected, but the folder isn't available yet.
net-shares-on = Shares on { $server }
# Goes back from one server's shares to the list of servers.
net-all-servers = All Servers
net-refresh = Refresh
# A section heading: the shared folders on a server.
net-shares = Shares
net-no-shares = This server has no shared folders you can see.
# Under a shared folder's name.
net-shared-folder = Shared folder
net-on-this-network = On this network
net-looking = Looking for servers…
net-none-found = No servers found. Use “Connect to Server…” to type an address.
# Kinds of server, under a server's name. Keep SMB and SFTP.
net-kind-smb = File sharing (SMB)
net-kind-sftp = Remote login (SFTP)
# A section heading, and the line under a connected share.
net-connected = Connected
net-disconnect = Disconnect
net-nothing-connected = Nothing connected yet.
net-disconnected = Disconnected
net-disconnect-failed = Could not disconnect
net-log-in-to = Log in to { $server }
net-connect-title = Connect to Server
net-needs-login = This server needs a user name and password.
# The addresses are examples; keep them as they are.
net-address-example = For example smb://nas.local/share, sftp://server, ftp://host or dav://host/path
net-address = Server address
net-guest = Connect as guest (no password)
net-user = User name
# A Windows network domain.
net-domain = Domain (optional)
net-password = Password
net-connect = Connect
net-bad-address = Start the address with smb://, sftp://, ftp:// or dav://
net-looking-at = Looking at { $server }…
net-connecting = Connecting to { $server }…
tip-close-esc = Close (Esc)

## Filters: show only some files in a folder, by type, name and date.

filters-show = Show the filters
# The strip above the files while a filter is on. $scope says which filter (from filters-global and the others); $rule what it shows.
filters-strip = { $scope } — { $rule }
# The same when this filter is used in place of others. $others lists their names.
filters-strip-instead = { $scope } — { $rule } (instead of { $others })
filters-turn-off = Turn Off
filters-turn-off-tip = Switch this filter off (its settings are kept)
filters-edit = Edit
# How many files the filter hides.
filters-hidden = { $count ->
    [one] { $count } hidden
   *[other] { $count } hidden
}
filters-no-folder = Open a folder to filter it.
# Which filter to edit: one for every folder, one for this folder, one for it and its subfolders.
filters-global = Global
filters-this-folder = This folder
filters-this-folder-below = This folder & below
# A filter set on a folder above this one. $name is that folder's name.
filters-folder-below = “{ $name }” & below
filters-global-tip = Global: for every folder that has no filter of its own
filters-this-folder-tip = This folder: only “{ $name }”
filters-below-tip = This folder & below: “{ $name }” and every folder inside it
filters-in-use-here = In use here
# $name is from filters-folder-below.
filters-in-use = In use: { $name }
filters-parent-tip = A filter set on a folder above this one; click to edit it
filters-use = Use these filters
filters-on = On
# Small headings, shown in capitals.
filters-type = Type
filters-name = Name
filters-modified = Modified
filters-types-note = Only the picked types show
# Three narrow buttons in a row: how the name filter works.
filters-contains = Contains
filters-excludes = Excludes
filters-includes = Includes
filters-excludes-hint = Hide names with…
filters-contains-hint = Show names with…
filters-reset = Reset
filters-reset-tip = Remove this filter
filters-note = Only one filter is used at a time. A folder's own filter comes first, then one set on a folder above it, then Global.
# Kinds of file to filter by, on narrow buttons in two columns.
filter-type-folders = Folders
filter-type-pictures = Pictures
filter-type-videos = Videos
filter-type-audio = Audio
filter-type-documents = Documents
filter-type-archives = Archives
filter-type-text = Code & text
filter-type-other = Other
# When a file was last changed, in a drop-down list.
filter-date-any = Any time
filter-date-today = Today
# The last 7 days, up to now (not the calendar week). Month and year are the last 31 and 366 days.
filter-date-week = Past week
filter-date-month = Past month
filter-date-year = Past year
filter-date-older = Older than a year
# Parts of a filter's one-line description, joined with " · ": "Pictures · name contains “IMG” · past week". $text is what was typed.
filter-name-contains = name contains “{ $text }”
filter-name-excludes = name without “{ $text }”
# $text is a pattern such as *.jpg.
filter-name-includes = names like { $text }
# The date part of the description, in lowercase where the language allows. $range is which one.
filter-date-summary = { $range ->
    [today] today
    [week] past week
    [month] past month
    [year] past year
    [older] older than a year
   *[any] any time
}
# A filter with nothing set.
filter-everything = everything

## Bulk Rename: renames several items at once, with a preview.

# $count is how many items are selected.
bulk-title = { $count ->
    [one] Rename { $count } item
   *[other] Rename { $count } items
}
# A small heading over the list of old and new names, shown in capitals.
bulk-preview = Preview
# Ways to rename, in a narrow list.
bulk-mode-insert = Insert / Overwrite
bulk-mode-date = Date / Time
bulk-mode-number = Numbering
bulk-mode-remove = Remove Characters
bulk-mode-replace = Search & Replace
bulk-mode-case = Uppercase / Lowercase
# Row labels on the left of the options; keep them short.
bulk-text = Text
bulk-position = Position
bulk-mode = Mode
bulk-format = Format
bulk-date-of = Date of
bulk-start-at = Start at
bulk-text-between = Text between
# Label before a choice of where the counter goes in each new name: "Before the name" or "After the name".
bulk-number-goes = Put the number
bulk-remove = Remove
bulk-starting-at = Starting at
bulk-find = Find
bulk-replace-with = Replace with
bulk-change-to = Change to
bulk-apply-to = Apply to
bulk-hint-text-to-insert = Text to insert
bulk-hint-between = e.g. “ - ” or “_”
bulk-hint-text-to-look-for = Text to look for
bulk-hint-leave-empty-to-remove-it = Leave empty to remove it
bulk-start = Start
bulk-end = End
bulk-insert = Insert
bulk-overwrite = Overwrite
bulk-last-modified = Last modified
bulk-now = Now
bulk-before-the-name = Before the name
bulk-after-the-name = After the name
bulk-lowercase = lowercase
bulk-uppercase = UPPERCASE
bulk-title-case = Title Case
bulk-sentence-case = Sentence case
bulk-name = Name
bulk-extension = Extension
bulk-name-and-extension = Name and extension
# After a number box: "3 characters". Starts with a space.
bulk-characters-suffix = {" "}characters
bulk-from = from
bulk-step = step
bulk-digits = digits
bulk-match-case = Match case
# $count items have a problem; $problem is the first one's, from the bulk-problem-* messages.
bulk-problems = { $count ->
    [one] { $count } can't be renamed. { $problem }
   *[other] { $count } can't be renamed. { $problem }
}
# $count of $total items get a new name.
bulk-changes = { $count } of { $total } will be renamed
bulk-done = { $count ->
    [one] Renamed { $count } item
   *[other] Renamed { $count } items
}
bulk-failed-title = Some items couldn't be renamed
bulk-problem-empty = Empty name
bulk-problem-slash = Names can't contain “/”
bulk-problem-invalid = Not a valid name
bulk-problem-same = Same name as another item
bulk-problem-exists = A file with this name already exists
# A file could not get its new name and stayed under a temporary one. $path is the file, $error the system's error, $temp the temporary name.
bulk-kept-as = { $path }: { $error } (kept as { $temp })

## Convert and Resize (with ffmpeg).

# $count is how many files; $name the file's name when there is one.
convert-title = { $count ->
    [one] Convert “{ $name }”
   *[other] Convert { $count } files
}
# Row labels; keep them short.
convert-to = Convert to
convert-quality = Quality
media-originals = Originals
# What happens to the original files.
media-keep = Keep them
convert-replace = Replace them
convert-replace-note = Originals go to the Trash once each one is converted.
# $ext is the new file extension, such as png.
convert-note = Saved next to the originals as .{ $ext }
convert-button = Convert
resize-one = Resize “{ $name }”
resize-many = { $count ->
    [one] Resize { $count } picture
   *[other] Resize { $count } pictures
}
resize-by = Resize by
resize-percentage = Percentage
resize-fit = Fit within
resize-scale = Scale
# The width and height a picture must fit in.
resize-box = Box
resize-overwrite = Overwrite them
resize-note-replace = Pictures are overwritten in place
resize-note-copies = New copies are named with their size
resize-button = Resize

## The file picker: the Open and Save window Rivet Files shows for other apps.

# Beside the file name field when saving.
picker-name = Name
# The file-type list when the app offered no "all files" choice.
picker-all-files = All files
picker-open-folder = Open Folder
# Right-click on a file while saving: take its name.
picker-use-name = Use This Name
picker-choose-files = Choose one or more files
picker-choose-file = Choose a file
picker-files-selected = { $count ->
    [one] { $count } file selected
   *[other] { $count } files selected
}
# Saving several files into one folder. $folder is the folder's name.
picker-save-into = { $count ->
    [one] Save { $count } file into “{ $folder }”
   *[other] Save { $count } files into “{ $folder }”
}
# Choosing a folder. $folder is its name.
picker-folder = Folder: { $folder }
picker-replace-one = Replace “{ $name }”?
picker-replace-one-body = A file with this name already exists here. Replacing it overwrites what's in it.
picker-replace-many = Replace { $count } files?
# $names lists the first few files' names.
picker-replace-many-body = { $names } and others already exist here. Replacing them overwrites what's in them.
picker-replace = Replace
# The main button when the app didn't name one.
picker-select = Select
picker-save = Save
# Window titles when the app didn't give one.
picker-title-folder = Select a Folder
picker-title-open-files = Open Files
picker-title-open-file = Open File
picker-title-save-file = Save File
picker-title-save-files = Save Files
# In column view, in place of a folder's list.
column-no-permission = No permission
column-unreadable = Can't be read

## Toolbar buttons, as the toolbar editor in Preferences names them.

tool-item-back = Back
tool-item-forward = Forward
tool-item-up = Parent folder
tool-item-reload = Reload
tool-item-home = Home
tool-item-computer = File System
tool-item-editlocation = Type a location
tool-item-pathbar = Location bar
tool-item-search = Search
tool-item-viewicons = Icon view
tool-item-viewlist = List view
tool-item-viewcompact = Compact view
tool-item-viewcolumns = Column view
tool-item-newfolder = New folder
tool-item-newtab = New tab
tool-item-terminal = Open in terminal
tool-item-showhidden = Show hidden files
tool-item-trash = Trash
tool-item-properties = Properties
tool-item-bookmark = Bookmark this folder
tool-item-sidebar = Show/hide sidebar
tool-item-peek = Show/hide Peek panel
tool-item-filters = Filters
tool-item-separator = Gap
tool-item-flexspace = Flexible space
tool-item-menu = Menu (when the menu bar is hidden)
# The three colors the desktop gives, for Rivet's own icons.
icon-color-primary = Primary
icon-color-secondary = Secondary
icon-color-tertiary = Tertiary

## What a running action is doing, in the status bar: "Copying “photo.jpg”…".

op-copy = Copying
op-move = Moving
op-trash = Moving to Trash
op-delete = Deleting
op-restore = Restoring
op-emptytrash = Emptying Trash
op-compress = Compressing
op-extract = Extracting
op-convert = Converting
op-resize = Resizing
op-error-copy-into-itself = Cannot copy a folder into itself
op-error-move-into-itself = Cannot move a folder into itself
op-error-cancelled = Cancelled
# Restoring from the Trash when its record of where the item came from is missing.
op-error-no-restore-info = No restore information
# Added to a copy's name when the name is taken: "photo (copy).jpg". Starts with a space.
copy-suffix = {" "}(copy)
# The same for later copies: "photo (copy 2).jpg". $n is the copy's number.
copy-suffix-n = {" "}(copy { $n })

## Errors from connecting to network places.

# gio is the program that connects; keep its name. $error is the system's error.
net-error-no-gio = gio is not available: { $error }
net-error-network-timeout = The network did not answer in time.
# A network share's name in the sidebar. $share is the shared folder, $server the computer.
net-share-on = { $share } on { $server }
net-error-login-loop = The server keeps asking for a login. Check the user name and password.
net-error-connect = Could not connect.
net-error-server-timeout = The server did not answer in time.
net-error-disconnect = Could not disconnect (is something still using it?)

## Making Rivet Files the file picker (Preferences, System).

# Why Rivet can't be the file picker, beside the setting.
picker-unavailable-flatpak = Not available inside Flatpak
picker-unavailable-system = The system sets where portals live
# "Preferences → System" names the page; keep the arrow.
picker-error-path = Rivet's path has a space or quote, which the session bus can't start. Link the terminal command (Preferences → System) or move Rivet somewhere simpler.
# $path is a settings file that is a link to another file.
picker-error-link = { $path } is a link; set the file picker where that file is generated
# A sound-only format offered for a video.
convert-mp3-sound-only = MP3 (sound only)
# ffmpeg is the program that converts; keep its name. $error is the system's error.
media-error-start = Could not start ffmpeg: { $error }
media-error-trash = Converted, but could not move the original to the Trash: { $error }
media-error-picture = Not a readable picture: { $error }
vice-not-installed = Rivet Vice isn't installed
vice-error-start = Rivet Vice couldn't be started: { $error }

## Tabs and folders.

# A tab showing search results. $query is the search.
tab-search = Search: { $query }
folder-error-permission = You do not have permission to view this folder.
folder-error-gone = This folder no longer exists.
folder-error-other = Could not open this folder: { $error }

## Adding Rivet Files to the desktop (Preferences, System).

desktop-error-no-exe = Could not find this program's own location.
desktop-error-default = Could not update the default applications list.
# $path is where the rivet-files command is.
desktop-error-real-file = { $path } is a real program file (probably from a package), so it was left alone.
desktop-error-real-file-short = That is a real program file, so it was left alone.
# rivet-files is the command's name; keep it. $path is where it now is.
desktop-linked = The rivet-files command now opens this build ({ $path }).
desktop-linked-everyone = The rivet-files command now opens this build for everyone ({ $path }).
# $command is a command line to paste into a terminal, on lines of its own.
desktop-error-password-command = The password prompt was canceled or isn't available. You can run this in a terminal instead (it's on your clipboard):

    { $command }
desktop-error-password = The password prompt was canceled or isn't available.
# What a development build won't add, put into rivet-xdg's dev-build-refuses: "This is a build, not an installed copy, so it doesn't add a launcher entry."
desktop-dev-launcher = a launcher entry
# The same, for making Rivet Files the file picker.
desktop-dev-picker = the file picker

## AI Tools in Preferences: what AI assistants can do in Rivet Files. Each tool's name, then a line about it.

tool-list = List a folder
tool-list-about = What is in a folder, folders first: each entry's name, kind (folder, file or link), size in bytes, when it last changed and its file type.
tool-move = Move or rename
tool-move-about = Move a file or folder into another folder, or to a new path, which renames it.
tool-copy = Copy
tool-copy-about = Copy a file, or a folder with everything in it, into another folder or to a new path.
tool-trash = Move to the trash
tool-trash-about = Move a file or folder to the trash, where the person can restore it from Rivet Files or another file manager.
tool-open_with = Open with an app
tool-open_with-about = Lists the apps that can open a file, the default one first, with their ids. Given an app, opens the file in it.

## The command line: rivet-files --help, and messages it prints. Keep option names (--home), the command name and MODE, FOLDER, FILE, SECS, DIR as they are.

# The top of the help. $version is the version number. "mcp" is a command name; keep it.
cli-help = Rivet Files { $version }: the file manager your friends will want

    Usage: rivet-files [OPTIONS] [FOLDER]
           rivet-files mcp

    With no FOLDER, Rivet opens the last place you were. A path, ~, or a file:// URL opens that folder.
    `rivet-files mcp` gives AI assistants tools to list, move, copy, trash and open files, over standard
    input and output (MCP), with no window. To open a folder called mcp, use rivet-files ./mcp.
# A heading over the list of options.
cli-options = Options:
# What each option does, one line each (a second line is indented to match).
cli-opt-help = Show this help and exit
cli-opt-version = Print the version and exit
cli-opt-home = Open the home folder
# MODE is one of the four words icons, list, compact or columns; keep those in English.
cli-opt-view = Start in icons, list, compact or columns view
cli-opt-tree = Show the sidebar as a folder tree
cli-opt-hide-menubar = Start with the menu bar hidden
cli-opt-decorations = Use the desktop's title bar
cli-opt-no-decorations = Use Rivet's own title bar
cli-opt-csd = Same as --no-decorations
cli-opt-screenshot = Save a picture of the window and exit
    (--screenshot=FILE.png also works)
cli-opt-measure = Open a window and exit after SECS seconds (default 15)
cli-opt-bench = Time folder reads without a window, then exit
cli-opt-export-icons = Write the logo icons and exit (default: data/icons)
cli-opt-install-desktop-entry = Add Rivet to the app launcher and exit
cli-opt-file-picker = Make Rivet the file picker other apps use, stop, or show which one is
cli-opt-portal = Run the file picker service (the session bus starts this)
cli-opt-pick = Show one picker window for a request read from stdin
# Printed by rivet-files --file-picker on, off and status.
cli-picker-on = Rivet is now the file picker.
cli-picker-off = Rivet is no longer the file picker.
# $app is the app that is the file picker.
cli-picker-status = File picker: { $app }
cli-picker-status-other = File picker: another app
# $why says why, from picker-unavailable-*.
cli-picker-status-unavailable = File picker: unavailable ({ $why })
# Keep on, off and status in English: they're what to type.
cli-picker-unknown = Unknown choice “{ $choice }”: use on, off or status
# $path is the desktop entry file written.
cli-installed = Installed { $path }
cli-install-failed = Could not install the desktop entry: { $error }

## Keyboard actions: menu items and rows on the Keyboard page.

action-new_folder = Create New Folder
action-new_document = Create New Document
# Opens a large preview of the selected file.
action-preview = Preview
action-open_in_terminal = Open in Terminal
action-add_bookmark = Add to Bookmarks
action-copy_location = Copy Location
action-rename = Rename…
# A way to show the files, in the View menu.
action-view_icons = Icons
# A way to show the files, in the View menu.
action-view_list = List
# A way to show the files, in the View menu.
action-view_compact = Compact
# A way to show the files, in the View menu.
action-view_columns = Columns
action-hidden_files = Show Hidden Files
# Shows or hides Peek, the panel that previews the selected item.
action-peek = Peek
action-status_bar = Status Bar
action-split_view = Split View
# In split view: moves to the other side.
action-next_pane = Other Pane
# Dresses the window like a program in a terminal.
action-terminal_mode = Terminal Mode
action-filters = Filters
# Go to the home folder.
action-home = Home
# Type a path to go to.
action-location = Location…
action-find = Search for Files…

## Keyboard page: groups, and keys that can't be changed.

group-vim-keys = Vim keys
key-step-through-the-preview = Step through the preview
key-copy-cut-paste = Copy / cut / paste
key-clear-the-selection = Clear the selection
key-move-between-items = Move between items
key-extend-the-selection = Extend the selection
key-first-last-item = First / last item
key-open = Open
key-complete-the-suggested-folder = Complete the suggested folder
key-search-subfolders-too-from-the-search-box = Search subfolders too, from the search box
key-go-to-a-tab = Go to a tab
# The panel is the desktop's top bar (Rivet Shell's App Menu shows the app's menus there).
key-open-the-menus-on-the-panel = Open the menus on the panel
key-move-down-up = Move down / up
# Vim keys: h and l move left and right; in the list they go to the parent folder and open.
key-left-right-in-the-list-parent-open = Left / right (in the list: parent / open)
key-parent-folder-open = Parent folder / open
# Vim keys: a number typed before a key repeats it.
key-counts-move-5-go-to-item-10 = Counts: move 5, go to item 10
# Vim keys: "Visual" is Vim's mode for selecting.
key-visual-select-as-you-move-esc-ends = Visual: select as you move (Esc ends)
key-copy = Copy
key-cut = Cut
key-paste = Paste
key-rename = Rename
key-move-to-trash = Move to Trash
key-hidden-files = Hidden files
key-back-forward = Back / forward
key-search-this-folder = Search this folder
key-quick-actions = Quick Actions
key-home = Home
# Keys written as words. Keep key names (Alt, Esc) and letters as they are.
keys-arrows = Arrows
keys-alt-1-to-alt-9 = Alt+1 to Alt+9
keys-d-d-or-x = d d or x
# Vim keys: the full stop, or z then h.
keys-or-z-h = . or z h
error-some-items-title = Some items could not be processed
