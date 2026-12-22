### Rivet Files, the file manager (apps/rivet-files). English is the source.
### A "flash" is a short message that shows in the status bar for a few seconds.

## Preferences pages: the sidebar names, each page's title and the line under it.

prefs-appearance = Appearance
prefs-views = Views
prefs-behavior = Behavior
# The page for the menu bar and the toolbar's buttons, in the sidebar.
prefs-menu = Menu
prefs-modules = Modules
prefs-system = System
prefs-ai-tools = AI Tools
prefs-keyboard = Keyboard
prefs-about = About
# The Menu page's title, at the top of the page.
prefs-menu-title = Menu and toolbar
prefs-appearance-about = How Rivet Files looks: style, colors, icons and fonts
prefs-views-about = How folders show their files
prefs-behavior-about = How clicks, deleting and the keyboard work
prefs-menu-about = Whether the menu bar shows, and the toolbar's buttons
prefs-modules-about = Extra tools you can turn on or off
prefs-system-about = How Rivet Files fits into the desktop and the terminal
prefs-ai-tools-about = What AI assistants can use, and when they ask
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
button-cancel = Cancel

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
