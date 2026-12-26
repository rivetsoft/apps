### Rivet Notes (apps/rivet-notes): Markdown notes in plain folders, called vaults, with links,
### tags and todos. English is the source.
### A vault is a folder of notes; a note is a Markdown (.md) file. A todo is a line with a box to
### tick; a super todo is one with a todo tag (#task), which gives it a due date and a priority.

## The command line: rivet-notes --help, and what it prints. Keep the command, its options
## (--note, --vault) and FOLDER, PATH, NOTE.md, ID, TITLE as they are.

help-title = Rivet Notes: Markdown notes in plain folders, with links, tags and todos
help-usage = Usage:
help-open = Open the window (on FOLDER as the vault, or the last one)
# Continues the line above: the window opens on that note.
help-note = …on that note (PATH from the top of the vault)
# Two lines, each about 50 characters at most.
help-file =
    Open a note in its vault, on a bullet (or #Heading);
    a file:// address works too
help-new = Make a note and open it
help-tags = List the tags in a vault, with how many notes have each
help-vaults = The vaults and the todo tag, for other Rivet apps
help-shell-plugin = Run as Rivet Shell's Notes plugin (the shell starts this)
# Two lines, each about 50 characters at most. MCP is a protocol's name.
help-mcp =
    Serve the vaults to AI assistants as tools, over standard
    input and output (MCP), with no window
help-desktop-entry = Add Rivet Notes to the app launcher (for this user)
help-help = This help
help-version = The version
# Two lines at the end of the help. .git and .obsidian are folder names.
help-vault =
    A vault is any folder: its .md files are the notes, its sub-folders their folders.
    Folders and files starting with a dot (.git, .obsidian) are left out.
cli-new-which-vault = rivet-notes: which vault? (rivet-notes new --vault FOLDER TITLE)
cli-tags-which-vault = rivet-notes: which vault? (rivet-notes tags FOLDER)
# $error is why, as the system says it.
cli-new-failed = rivet-notes: couldn't make the note: { $error }
# $path is the launcher entry's file.
cli-added = Added { $path }
cli-window-failed = rivet-notes: couldn't open the window: { $error }
error-no-program = couldn't find this program: { $error }
error-write = couldn't write { $path }: { $error }
# What a development build won't add, put into rivet-xdg's dev-build-refuses: "This is a build, not an installed copy, so it doesn't add a launcher entry."
desktop-dev-launcher = a launcher entry
# A new note's name when it's given none. Also its file's name (Untitled.md).
untitled = Untitled
# A note made as a copy of another, beside it. $name is the note's name. Also a file name.
duplicate-name = { $name } copy

## Dates. $us is 1 in American English, which puts the month first. $month and $weekday are
## rivet-i18n's names for them (short or in full, as each note says).

# A day this year, short: "5 Mar". $month is short.
date-day-month = { $us ->
    [1] { $month } { $day }
   *[0] { $day } { $month }
}
# A day, short: "5 Mar 2026". $month is short.
date-day-month-year = { $us ->
    [1] { $month } { $day }, { $year }
   *[0] { $day } { $month } { $year }
}
# Today, in a message after making today's note: "Thursday 5 March". Names in full.
date-weekday-day-month = { $us ->
    [1] { $weekday }, { $month } { $day }
   *[0] { $weekday } { $day } { $month }
}
# A day in full, as a tooltip: "Thursday 5 March 2026". Names in full.
date-full = { $us ->
    [1] { $weekday }, { $month } { $day }, { $year }
   *[0] { $weekday } { $day } { $month } { $year }
}
# Over the date picker's days: "March 2026". $month is in full.
date-month-year = { $month } { $year }
# A date and a time of day: "5 Mar 2026, 14:05".
date-time = { $date }, { $time }

## The window: menus. Menu items are Title Case in English.

menu-file = File
menu-edit = Edit
menu-format = Format
menu-view = View
menu-help = Help
# Opens the Todos page, every super todo in the vault.
menu-todos = Todos
# A submenu listing the vaults.
menu-switch-vault = Switch Vault
menu-open-vault = Open Folder as Vault…
menu-show-vault-folder = Show Vault Folder
# In the Switch Vault submenu, when there are none.
menu-no-vaults = No vaults yet
# How the sidebar shows folders and tags: three choices.
menu-by-folder = By Folder
menu-by-tag = By Tag
menu-tags-below = Tags Below Folders
# A small line under the three choices above.
menu-drag-hint = Or drag a panel's title in the sidebar
# Shows the note's properties (its frontmatter) above its text.
menu-properties = Properties
# Live mode shows Markdown rendered except the line being edited.
menu-live-mode = Live Mode
# The path of folders above the note's title.
menu-breadcrumbs = Breadcrumbs
menu-center-notes = Center Notes by Default
menu-status-bar = Status Bar
# Zooms out of a bullet the note is zoomed into.
menu-zoom-out = Zoom Out
menu-about = About Rivet Notes

## The window: messages in the status bar and over the note.

# The title of the folder picker.
vault-open-title = Open Folder as Vault
# The window's title when no vault is open, and wherever the vault's name would go.
no-vault = No vault
msg-no-folder = There's no folder { $path }
msg-open-failed = Couldn't open { $path }
# $error is why, as the system says it, in any message with it.
msg-save-failed = Couldn't save: { $error }
# Added after another message when the window was closed with a note that couldn't be saved.
msg-close-again = Close again to quit without saving it.
msg-merged = Merged the changes made to this note elsewhere.
# $name is the name of a second note, which holds this computer's version.
msg-copied = This note changed elsewhere too, so your version is in "{ $name }".
# $date is today, such as "Thursday 5 March".
msg-daily-made = Made today's note, { $date }.
msg-daily-folder-failed = Couldn't make the daily notes folder. Check that you can write where it goes. ({ $error })
msg-daily-failed = Couldn't make today's note. Check that you can write to the daily notes folder. ({ $error })
msg-new-failed = Couldn't make the note: { $error }
# $name is a note's or folder's new name.
msg-exists = "{ $name }" already exists there.
msg-rename-failed = Couldn't rename: { $error }
# Moving a note or folder ($name) into a folder ($folder) that has one by that name.
msg-taken = There's already a "{ $name }" in { $folder }.
msg-taken-top = There's already a "{ $name }" at the top of the vault.
msg-moved = Moved "{ $name }" to "{ $folder }".
msg-moved-top = Moved "{ $name }" to the top of the vault.
msg-move-failed = Couldn't move it: { $error }
msg-duplicate-failed = Couldn't duplicate: { $error }
msg-trashed = Moved "{ $name }" to the Trash.
# gio is a program's name.
msg-trash-failed = Couldn't move it to the Trash (gio is needed).

## Rivet memories: a vault of what each Rivet (an AI helper in the Riveting app) remembers.
## Rivet memories is its name and stays as it is; Riveting and Burrow Bubble are app names.

memories-ask-title = Add Rivet memories as a vault?
memories-ask-line = Each Rivet's and each room's memory is a note in it.
memories-ask-add = Add Vault
memories-ask-no = Don't Add
memories-now-server = Your Rivets run on Burrow Bubble now, so Rivet memories shows their memories from there.
memories-now-here = Your Rivets run on this computer again, so Rivet memories shows their memories here.
memories-stopped = Your Rivets no longer run on Burrow Bubble, so Rivet memories stopped syncing. Its notes stay on this computer.
# $name is Rivet memories. File → Switch Vault is the menu and its item.
memories-added = { $name } is in your vaults now. Switch to it from File → Switch Vault.
msg-location-copied = Location copied
msg-open-folder-failed = Couldn't open the folder: { $error }
msg-folder-failed = Couldn't make the folder: { $error }
# Zoomed into a bullet (a list item shown on its own) that has since been deleted.
msg-bullet-gone = That bullet isn't in this note anymore.
msg-block-moved = That block moved to { $note }.
# A block is a paragraph, list item, heading or quote; a link can point at one.
msg-no-block = There's no block here to link to.
msg-block-id-failed = Couldn't add a block ID to that note. Check that you can write to it.
# A problem shown over the window's bottom edge; a click hides it. For screen readers, and its tooltip.
msg-hide = Hide message
msg-hide-tip = Click to hide
# A tooltip: what a button does, and its keys in brackets. $keys is such as "Ctrl+N".
tip-keys = { $words } ({ $keys })
# "Top of the vault": the vault's own folder, above every folder in it.
top-of-vault = Top of the vault

## The toolbar and the status bar.

# The menu button's tooltip when the menus are in it.
toolbar-menu = Menu
toolbar-sidebar = Sidebar
# The + button's tooltip when daily notes are on: it offers both.
toolbar-new-or-daily = New note or daily note
# The same, with each one's keys: $new and $daily are such as "Ctrl+N".
toolbar-new-or-daily-keys = New note ({ $new }) or daily note ({ $daily })
# The + button's menu.
toolbar-new-note = New Note
toolbar-daily-note = Daily Note
# The + button's tooltip when daily notes are off.
toolbar-new-note-tip = New note
# Peek is the panel on the right with the open note's details.
toolbar-peek = Peek: this note's details and display
# The graph shows notes as dots and their links as lines. A button and its tooltip.
toolbar-graph = Graph
toolbar-todos = Todos: every super todo in the vault
# The search box's placeholder. A #tag finds notes with that tag.
toolbar-search = Search notes, or #tag
# Tooltip on the vault's name in the status bar: $path is its folder, on the first line.
status-vault-tip =
    { $path }
    Switch vaults from File → Switch Vault
# How many words the open note has.
status-words = { $count ->
    [one] { $count } word
   *[other] { $count } words
}

## The window when nothing is open.

# The page when the vault has no notes. A heading, a line and a button.
empty-title = No notes yet
empty-line = Make one, or add Markdown files to this folder.
empty-new = New Note
# Two lines in the middle of the page when no note is open.
empty-pick-left = Pick a note on the left
empty-pick-quick = Pick a note with Ctrl+P
empty-or-new = or make a new one with Ctrl+N
# The first start, before any vault is open, under the app's name.
welcome-line = A vault is a folder of Markdown notes. Open one to start.
# A small heading over a list of vaults opened before.
welcome-recent = Recent vaults

## The sidebar: folders and tags, each a panel. Menu items are Title Case.

side-open = Open
side-new-note = New Note…
side-new-folder = Create New Folder…
side-rename = Rename…
side-duplicate = Duplicate
side-trash = Move to Trash…
# Shares a note by a link, through Burrow Bubble.
side-share = Share…
# Copies the file's path.
side-copy-location = Copy Location
side-show-in-folder = Show in Folder
side-open-in-files = Open in File Manager
side-collapse = Collapse
side-expand = Expand
side-collapse-all = Collapse All
side-expand-all = Expand All
# $tag is a tag's name, such as "work". The # stays.
side-only-tag = Show Only #{ $tag }
# The group of notes with no tags, on the Tags panel.
side-untagged = Untagged
side-no-tags = No tags yet. Add them in a note's properties, or write #tag in its text.
# Over the search results: how many notes match. Shown in capitals.
side-found = { $count ->
    [one] { $count } found
   *[other] { $count } found
}
# The line between two panels, which drags to give one more room. For screen readers, and its tooltip.
side-splitter = Share the room between panels
side-splitter-tip = Drag to share the room
# Beside a panel ($panel: Folders or Tags) dragged by its title: where it will go.
side-drop-tab = { $panel } (as a tab)
side-drop-above = { $panel } (above)
side-drop-below = { $panel } (below)
# Shown while a note is dragged below the folders.
side-drop-top = Move to the top of the vault
# A panel's title bar, for screen readers.
side-fold-panel = Fold this panel
side-panel-bar = Panel title bar
# For screen readers: a panel's icon drags to move it. $panel is Folders or Tags.
side-move-panel = Move { $panel }
# The panel's ⋯ menu: show panels as tabs, or one above the other.
side-tabs = Tabs
side-stacked = Stacked
side-panel-options = Panel Options
side-panel-options-tip = Panel options
# In a note's tooltip. $date is a date and time, such as "5 Mar 2026, 14:05".
side-edited = Edited { $date }
# The sidebar's two panels.
panel-folders = Folders
panel-tags = Tags

## The note: its header, title and text.

# The button that opens the reading view (the note shown as a page, not edited).
note-reading-view = Reading view
note-read = Read
# The editing mode's button: its words when its icon is missing, and its tooltips.
note-mode-live = Live
note-mode-live-tip = Live mode: rendered except the line you're on. Click for source mode
note-mode-source-tip = Source mode: Markdown as written. Click for live mode
# The note's title, which is also its name: for screen readers, and its tooltip.
note-title = Note title
note-title-tip = Click to rename the note
# The empty note's placeholder.
note-placeholder = Write in Markdown…
# The note's text, for screen readers.
note-text = Note
# The breadcrumbs above a note zoomed into a bullet: tooltips and the zoom-out button.
crumb-whole-note = Zoom out to the whole note
crumb-bullet = Zoom out to this bullet
crumb-zoom-out = Zoom Out
crumb-zoom-out-tip = Zoom out (Esc)
# The handle beside a line that drags it: for screen readers, and its tooltip.
grip-line = Move this line
grip-lines = Move these lines
grip-line-tip = Drag to move this line
grip-lines-tip = Drag to move these lines
# In Rivet memories. Rivets are AI helpers; each reads only certain notes.
memories-not-read = Your Rivets don't read this note: each reads its own memory, its room's and the shared memory.
# $kb is a number of kilobytes.
memories-too-long = This memory is over { $kb } KB, so its Rivet adds nothing more to it until some lines come out.

## The note's right-click menus. Menu items are Title Case.

text-undo = Undo
text-redo = Redo
text-cut = Cut
text-copy = Copy
text-paste = Paste
text-delete = Delete
text-select-all = Select All
# Copies a link to the heading or block (paragraph, list item) the menu was opened on.
text-copy-heading-link = Copy Heading Link
text-copy-block-link = Copy Block Link
# A bullet is an item of a journal block, a list whose items fold, move and zoom.
bullet-zoom-in = Zoom In
bullet-fold = Fold
bullet-unfold = Unfold
bullet-copy-link = Copy Bullet Link
# Copies a file:// address for the bullet, which opens it from other apps.
bullet-copy-file-link = Copy File Link
bullet-move-up = Move Up
bullet-move-down = Move Down
bullet-indent = Indent
bullet-outdent = Outdent
# A submenu: the mark in front of a bullet, as in a bullet journal.
bullet-signifier = Signifier
# Moves an open todo to today's daily note.
bullet-migrate = Migrate to Today
bullet-delete = Delete
# The signifiers: what kind of bullet it is.
signifier-todo = Todo
signifier-done = Done
signifier-event = Event
signifier-note = Note
signifier-migrated = Migrated
signifier-scheduled = Scheduled
signifier-cancelled = Cancelled

## The format bar over selected text: tooltips and the words shown when an icon is missing.

fmt-code = Code
fmt-list = List
fmt-bulleted-list = Bulleted list
fmt-numbered-list = Numbered list

## Lists under the cursor (slash commands, links): the keys line at their foot, such as
## "Up/Down choose · Enter add · Esc close". Each word follows its key.

legend-choose = choose
legend-add = add
legend-link = link
legend-close = close
legend-open = open
legend-create = create
legend-insert = insert
legend-run = run
legend-enter-or-tab = Enter or Tab

## Questions.

prompt-new-note = New Note
prompt-new-folder = New Folder
prompt-create = Create
# The field's placeholder.
prompt-title = Title
prompt-folder-name = Folder name
# Where the note or folder will go: $folder is a folder's path.
prompt-in = In "{ $folder }"
prompt-at-top = At the top of the vault
# The question's title and its button.
prompt-rename = Rename
prompt-new-name = New name
# $name is a note's or folder's file name.
prompt-trash-title = Move "{ $name }" to the Trash?
prompt-trash-folder = The folder and its notes go to the Trash.
prompt-trash-note = You can get it back from the Trash.
prompt-trash = Move to Trash
# The open note was changed by another program while it had unsaved changes. "Theirs" is
# the other program's version, "Mine" the one being edited.
prompt-changed-title = The note changed on disk
prompt-changed-line = Another program changed it while you had unsaved changes.
prompt-changed-load = Load Theirs
prompt-changed-keep = Keep Mine

## Peek: the panel on the right about the open note. Card titles are shown in capitals. The
## names in its rows have a narrow column (about 12 letters) before they're cut off.

peek-display = Display
# How wide the note's text is: two buttons' tooltips.
peek-full-width = Full width
peek-centered = Centered
# A small button that sets this note's width back to the default; its tooltip says which.
peek-reset = Reset
peek-reset-centered = Back to the default (centered)
peek-reset-full = Back to the default (full width)
peek-show-properties = Show properties
peek-no-note = Open a note to see its details
# Card titles with how many there are, two spaces before the number.
peek-backlinks = Backlinks  { $count }
peek-links = Links  { $count }
peek-open-note = Open this note
# A link to a note that doesn't exist yet; a click makes it.
peek-not-made = Not made yet
peek-file = File
peek-name = Name
peek-folder = Folder
peek-size = Size
peek-words = Words
peek-characters = Characters
peek-lines = Lines
peek-reading-time = Reading time
# How long the note takes to read.
peek-minutes = { $count ->
    [one] About { $count } min
   *[other] About { $count } min
}
peek-location = Location
peek-dates = Dates
peek-edited = Edited
peek-created = Created
peek-saved = Saved
# When the note was saved: not yet, or today at $time (such as "14:05").
peek-saving = Not yet (saving…)
peek-today-at = Today at { $time }
peek-yesterday-at = Yesterday at { $time }
peek-unchanged = Unchanged since opened
peek-properties = Properties
peek-no-properties = No properties
# Peek on the Todos page: counts.
peek-todos = Todos
peek-due = Due
peek-where = Where
peek-notes = Notes
peek-todo-tags = Todo tags

## The Todos page: every super todo in the vault, as a list or a board of three columns.

todos-list = List
todos-board = Board
# The board's columns, and a todo's progress.
todos-to-do = To do
todos-in-progress = In progress
todos-done = Done
# A todo's own words, when it has none.
todos-no-text = (no text)
# A todo with no words, for screen readers and as a popover's title.
todos-todo = Todo
# $tag is the todo tag, without its #.
todos-none = No todos yet. Tag a todo with #{ $tag } to add it here
todos-nothing-matches = Nothing matches
# An empty board column.
todos-nothing-here = Nothing here
todos-search = Search todos
# For screen readers, on a card of the board.
todos-card-described = Opens its note. Left and Right move it a column, Space ticks it
todos-card-tip = Click to open its note · drag to another column
# On a row of the list, for screen readers. $note is the note's name.
todos-row-described = { $note }. Space ticks it
todos-row-described-done = Done. { $note }. Space ticks it
todos-row-tip = Open { $note }
# The page's title count: how many todos aren't done.
todos-open-count = { $count ->
    [one] { $count } open
   *[other] { $count } open
}
# Which todos the list shows.
todos-open = Open
todos-all = All
todos-by-due = By due date
todos-by-priority = By priority
todos-by-note = By note
todos-any-time = Any time
todos-overdue = Overdue
todos-due-today = Due today
todos-next-7-days = Next 7 days
todos-no-date = No date
todos-today = Today
# Group headings in the list, shown in capitals.
todos-later = Later
todos-no-priority = No priority
todos-low-priority = Low priority
todos-medium-priority = Medium priority
todos-high-priority = High priority
# $tag is a tag's name. For screen readers, and the tag buttons' tooltips.
todos-tag = Tag { $tag }
todos-every-tag = Show every tag
todos-only-tag = Only this tag
todos-changed = That todo changed; showing it again.
# A todo's popover: its parts' headings, shown in capitals.
todos-progress = Progress
todos-priority = Priority
todos-tags = Tags
todos-mark-done = Mark done
todos-mark-not-done = Mark not done
todos-close = Close
todos-close-tip = Close (Esc)
todos-remove-due = Remove Due Date
todos-remove-due-tip = No due date
# Opens a date picker.
todos-date = Date…
todos-remove-tag = Remove tag { $tag }
todos-remove-tag-tip = Remove this tag
# The new tag field: its placeholder, and its name for screen readers.
todos-add-tag-hint = add tag
todos-add-tag = Add tag
# Turns a super todo back into a plain one.
todos-make-plain = Make Plain Todo
todos-make-plain-described = Drops its todo tag, due date and priority
todos-make-plain-tip = Make it a plain todo again: drops its todo tag, due date and priority
todos-edit-text = Edit Text
todos-edit-text-tip = Put the cursor at the end of the todo's line
# A due date in words. Days of the week and dates are written by the app.
due-tomorrow = Tomorrow
due-yesterday = Yesterday
due-next-week = Next week
due-late = { $count ->
    [one] { $count } day late
   *[other] { $count } days late
}
# A super todo's priority.
priority-none = None
priority-low = Low
priority-medium = Medium
priority-high = High

## Properties: a note's frontmatter, as names and values. Each value has a type.

prop-type-text = Text
prop-type-number = Number
prop-type-checkbox = Checkbox
prop-type-date = Date
prop-type-list = List
prop-type-tags = Tags
prop-type-link = Link
# A value kept exactly as it's written in the file, such as nested YAML.
prop-type-raw = As written

## Linking to a heading or block: the kind of each block in the list of suggestions.

target-heading = Heading
target-bullet = Bullet
target-paragraph = Paragraph
target-quote = Quote
target-code = Code
target-table = Table
# A button over a note with no properties: starts a frontmatter block. Its words, name and tooltip.
props-add-block = +  Add properties
props-add-block-name = Add Properties
props-add-block-tip = Start a frontmatter block for this note
props-fold = Fold the properties
props-show = Show the properties
# Adds one more property.
props-add-one = +  Add property
# $kind is a property's type, such as Text or Date.
props-type-is = Type: { $kind }
props-type-tip = Type: { $kind } (click to change)
props-type = Type
props-name = Property name
props-add = Add
props-cancel = Cancel
# $name is a property's name, such as "status".
props-property = Property { $name }
props-property-described = { $kind }. Opens its menu to change its type, rename or remove it
props-property-tip =
    { $name } · { $kind }
    Click to change its type, rename or remove it
# YAML is a file format's name.
props-nested = Nested YAML: edit it in the file
props-nested-tip = Nested YAML, kept as written. Edit it in the file's text.
props-rename = Rename…
props-remove = Remove
props-remove-property = Remove Property
props-remove-property-tip = Remove this property
# $item is a list value, such as a tag.
props-remove-item = Remove { $item }
# An empty value's placeholder.
props-empty = Empty
props-value = Value
props-add-item = Add item
props-not-a-number = Not a number
# YYYY-MM-DD shows how a date is written: year, month and day. Keep it as it is.
props-date-format = Dates are written YYYY-MM-DD
props-pick-date = Pick a Date
props-pick-date-tip = Pick a date
props-open-link = Open Link
props-open-link-tip = Open the link
props-previous-month = Previous month
props-next-month = Next month
# The date picker's column heads, two letters for each day. $day is 1 for Monday to 7 for Sunday.
picker-weekday = { $day ->
    [1] Mo
    [2] Tu
    [3] We
    [4] Th
    [5] Fr
    [6] Sa
   *[7] Su
}

## Quick Open (Ctrl+P), Quick Actions and the template lists: a box to type in over a list.
## Actions are Title Case in English; their groups are shown beside them.

quick-open-hint = Go to a note…
quick-open-none = No matching notes
quick-template-new-hint = New note from a template…
quick-template-insert-hint = Insert a template…
quick-template-none = No matching templates
# $folder is the templates folder's name.
quick-no-templates = No templates yet. Notes in the { $folder } folder are templates.
quick-actions-hint = Type a command or option…
quick-actions-none = No matching commands
qa-group-note = Note
qa-group-todos = Todos
qa-group-view = View
qa-group-editor = Editor
qa-group-theme = Theme
qa-group-app = App
qa-group-vault = Vault
qa-group-plugin = Plugin
qa-new-note = New Note
qa-new-folder = New Folder
qa-new-from-template = New Note from Template…
qa-insert-template = Insert Template…
qa-daily-note = Daily Note
qa-todos-page = Todos Page
qa-super-todo = Make Super Todo
qa-reading-view = Reading View
qa-graph = Graph
qa-graph-note = Graph of This Note
qa-switch-panels = Switch Folders and Tags
qa-sidebar = Sidebar
qa-peek = Peek
qa-menu-bar = Menu Bar
qa-colored-headings = Colored Headings
qa-zen = Zen Mode
qa-zen-dim = Dim Other Paragraphs in Zen Mode
qa-follow-system = Follow System
qa-light = Light
qa-dark = Dark
qa-preferences = Preferences
qa-keyboard = Keyboard Shortcuts
qa-reload = Reload Vault
# $name is a vault's name.
qa-switch-to = Switch to { $name }

## Preferences: its pages (in a sidebar, each with a line under its title) and their cards.
## Keywords are more words the sidebar's search finds a page by: translate them as search
## words, and keep app names (claude, codex) as they are.

page-editor = Editor
page-sidebar = Sidebar
page-vaults = Vaults
# Parts of the app that can be turned on or off.
page-modules = Modules
page-plugins = Plugins
page-appearance-about = Light or dark, the accent, icons and the note's width
page-editor-about = Live or source editing, fonts, spelling and attachments
page-sidebar-about = How folders and tags share the sidebar
page-vaults-about = Your vaults, and vaults shared with you
page-modules-about = Super todos, journal blocks, daily notes and templates
# Burrow Bubble is a server people host; "your Burrow" is theirs.
page-cloud-about = Your Burrow, and what syncs with it
page-tools-about = What AI assistants can use, and when they ask
page-plugins-about = What plugins add to Notes, and which are on
page-keyboard-about = Keys and what they do
page-appearance-keywords = theme dark light colors menu bar headings
page-editor-keywords = markdown font spacing properties frontmatter save zen focus dim spelling spell check dictionary language
page-sidebar-keywords = folders tags panels
page-vaults-keywords = folders open add shared
page-modules-keywords = todo daily journal templates
page-cloud-keywords = sync server pair
page-tools-keywords = ai assistant agent tools claude codex
page-plugins-keywords = plugins extensions add-ons panels templates commands
page-keyboard-keywords = shortcuts keys
page-about-keywords = version
# The About page's line under the app's name.
about-line = Markdown notes in plain folders, with links, tags and todos.

prefs-icons = Icons
prefs-icon-set = Icon set
prefs-icons-rivet = Rivet's own
prefs-icons-rivet-tip = Rivet's icon kit, colored from your theme
prefs-icons-desktop = Desktop icon theme
prefs-note-width = Default note width
prefs-full-width-tip = The text uses the whole window
prefs-centered-tip = The text keeps to a readable column in the middle
prefs-width-hint = A width chosen in Peek is kept for that note.
prefs-headings = Headings
prefs-colored-headings = Colored headings
prefs-colored-headings-hint = Each level gets a color from your theme, in live mode and the reading view.
prefs-window = Window
prefs-menu-bar = Menu bar
prefs-status-bar = Status bar
prefs-breadcrumbs = Breadcrumbs above the note's title
prefs-editing-mode = Editing mode
# Source mode shows Markdown as written.
prefs-source = Source
prefs-source-tip = Markdown as written, with colors
prefs-live-tip = Rendered, except the line you're editing
prefs-live-hint = Live: you still write Markdown, but each line shows rendered once you leave it.
prefs-attachments = Attachments
prefs-attachments-folder = Attachments folder
prefs-attachments-hint = Files dropped on a note are copied here and linked where the cursor is; pictures show in the note.
prefs-fonts = Fonts
prefs-font-interface = Interface
prefs-font-editor = Editor
prefs-font-mono = Monospace
# $name is a font's name.
prefs-font-desktop = Like the desktop ({ $name })
prefs-font-system = System ({ $name })
prefs-font-same = Same as the interface
prefs-line-spacing = Line spacing
prefs-compact = Compact
prefs-comfortable = Comfortable
prefs-roomy = Roomy
prefs-editor-size = Editor size
prefs-small = Small
prefs-medium = Medium
prefs-large = Large
prefs-larger = Larger
# A sample line in the note font, and one in the monospace font, written as code.
prefs-font-sample = Notes are written in this font.
prefs-font-sample-code = let code = "in this one";
prefs-mono-hint = Monospace is for code blocks, `inline code` and other embedded text.
prefs-show-properties = Show properties (the frontmatter) above the text
prefs-autosave = Notes save a second after you stop typing.
prefs-spelling = Spelling
prefs-spell-check = Underline misspelled words
# Hunspell is the name of the dictionaries' format.
prefs-spell-none = Install a Hunspell dictionary for your language to check spelling.
prefs-spell-language = Language
# The language choice that follows the system's language. $name is a language, such as "English (United States)".
prefs-spell-system = Like the system
prefs-spell-system-named = Like the system: { $name }
prefs-spell-no-system = There's no dictionary for the system's language. Pick one to check spelling.
prefs-spell-hint = Right-click an underlined word for suggestions.
prefs-zen = Zen mode
prefs-zen-dim = Dim all but the paragraph you're writing
prefs-zen-hint = Zen mode shows only the note. Esc leaves it.
# $keys is Zen mode's keys, such as "F12".
prefs-zen-hint-keys = Zen mode ({ $keys }) shows only the note. Esc or { $keys } leaves it.
prefs-panels = Panels
prefs-tabs-tip = Folders and tags share the sidebar
prefs-tabs-tip-keys = Folders and tags share the sidebar ({ $keys } switches)
prefs-stacked-tip = Tags below folders
prefs-super-todos = Super todos
prefs-super-todos-hint = A todo with a todo tag gets a due date, priority and tags, and shows on the Todos page.
# A bullet journal's lists: bullets that fold, move and zoom.
prefs-journal = Journal blocks
prefs-journal-hint = Bullets you can fold, move, select and zoom into. Your lists stay plain Markdown either way.
prefs-daily = Daily notes
prefs-daily-hint = A note for each day, named by its date. Ctrl+D (or the + button) opens today's, making it if needed.
prefs-daily-folder = Daily notes folder
prefs-choose = Choose…
# $path is today's note's file, such as "Daily/2026-03-05.md".
prefs-daily-today = Today's note: { $path }
prefs-daily-today-fresh = Today's note: { $path } (the folder is made when needed)
prefs-daily-template = Template
prefs-none = None
prefs-templates = Templates
prefs-templates-hint = Notes in this folder are templates. They stay out of search, tags and the Todos page.
prefs-templates-folder = Templates folder
prefs-templates-none = No templates yet. Add a note to this folder to make one.
prefs-templates-count = { $count ->
    [one] { $count } template. Ctrl+Alt+N makes a note from one.
   *[other] { $count } templates. Ctrl+Alt+N makes a note from one.
}
prefs-your-vaults = Your vaults
prefs-none-yet = None yet.
prefs-forget = Forget
prefs-forget-tip = Take it off this list (the folder stays as it is)
# Buttons beside a vault: Open for the one that's open (shown off), Switch for the others.
prefs-vault-open = Open
prefs-vault-switch = Switch
prefs-add-memories = Add Rivet Memories
prefs-add-memories-tip = Where Riveting keeps what each Rivet and room remembers
prefs-shared = Shared with me
# $name is the person who shared a vault.
prefs-shared-read = Shared by { $name }, to read
prefs-shared-change = Shared by { $name }, to read and change
prefs-add-shared = Add to Notes
prefs-add-shared-tip = Keeps a copy on this computer, synced with the server

## Burrow Bubble: syncing vaults with a server the person hosts. "Your Burrow" is their server.

cloud-why = Pair this computer with your Burrow to keep your vaults the same on every device.
cloud-settings = Keeps Notes' look, fonts and editor choices the same on every paired computer.
cloud-sync-vaults = Sync vaults
cloud-sync-vaults-on = Keeps each vault turned on here the same on every paired device.
cloud-sync-vaults-off = No vault syncs while this is off. Each vault keeps its own switch for when it's on again.
cloud-not-paired-again = This computer isn't paired with a Burrow Bubble server any more. Pair it again.
# $name is a vault's name.
cloud-stopped = { $name } stopped syncing. Its notes stay here and on the server.
# Burrow Bubble's sync status words name what syncs: here, the open vault.
sync-this-vault = this vault
sync-not-paired = This computer isn't paired with a Burrow Bubble server any more. Pair it in Preferences.
sync-memories-refused = Your Rivets' memories go to Burrow Bubble with your Rivets: use Move My Rivets in Riveting.
# $name is a vault's name.
sync-on = { $name } syncs with Burrow Bubble now.
sync-on-again = { $name } syncs with Burrow Bubble again.
sync-bad-folder = This folder can't be a vault on the server.
sync-folder-failed = Couldn't make a folder for { $name }: { $error }
sync-keep-failed = Couldn't keep what was synced: { $error }
sync-read-failed = Couldn't read { $path }: { $error }
sync-trash-failed = Couldn't move { $path } to the Trash: { $error }
# $by is the person who shared the vault.
sync-shared-added = { $name } is in Notes now, shared by { $by }.
sync-other-server = This vault syncs with another server. Turn its sync off and on again to use this one.
sync-off = Sync is off for this vault.
sync-share-ended = { $name } is no longer shared with you. Its notes stay on this computer.
# $status is a number, such as 500.
sync-server-answered = The server answered { $status }.
# What a sync pass did, in a sentence or two. A change is one note or file.
sync-up-to-date = Up to date.
sync-sent = { $count ->
    [one] Sent { $count } change.
   *[other] Sent { $count } changes.
}
sync-got = { $count ->
    [one] Got { $count } change.
   *[other] Got { $count } changes.
}
sync-sent-got = Sent { $sent } and got { $got } changes.
sync-merged = { $count ->
    [one] Merged changes from another device into { $count } note.
   *[other] Merged changes from another device into { $count } notes.
}
# The cloud icon is in the status bar.
sync-kept-both = { $count ->
    [one] Kept both versions of { $count } note changed on another device too. Choose what to keep from the cloud icon.
   *[other] Kept both versions of { $count } notes changed on other devices too. Choose what to keep from the cloud icon.
}
sync-synced-vaults = { $count ->
    [one] Synced { $count } vault.
   *[other] Synced { $count } vaults.
}
# When the last pass was: $ago is such as "a moment ago" or "3 minutes ago", from Burrow Bubble's words.
sync-ago = Synced { $ago }.
sync-just-now = Synced a moment ago.
# A vault someone shared. $name is that person.
share-ended = { $name } no longer shares this vault with you. Its notes stay on this computer.
share-read-only = Shared by { $name }, to read. A note you change here stays on this computer.
share-by = Shared by { $name }.

## Rivet Shell's Notes plugin: an item on the desktop's panel with a menu, and entries in the
## launcher. Plugins and Notes in "Plugins, Notes" are the shell's Settings page and its card.

shell-no-vault = No vault chosen
shell-choose-vault = Choose a vault…
shell-choose-vault-sub = Opens Settings; it's under Plugins, Notes
# A heading with how many open todos there are.
shell-todos-count = Todos · { $count }
shell-no-todos = No open todos
shell-more = { $count } more in Notes…
shell-latest = Latest notes
# $name is the vault's name.
shell-open = Open { $name }
shell-in = In { $name }
# The panel item's tooltip: the vault, and how many todos are due today or late.
shell-tooltip-due = { $count ->
    [one] { $name } · { $count } todo due
   *[other] { $name } · { $count } todos due
}
# A desktop notification's title.
shell-due-today = { $count ->
    [one] { $count } todo is due today
   *[other] { $count } todos are due today
}
shell-new-failed = Couldn't make the note
# When a note was changed, kept short.
shell-just-now = a moment ago
shell-minutes-ago = { $count } min ago
shell-hours-ago = { $count } h ago
shell-yesterday = yesterday
shell-days-ago = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}

## Resolving a note changed on two devices: both versions were kept, the second as a
## "conflict copy". The person keeps one, both, or parts of each.

# Who a version is from: this computer, a device by its name, or one not known.
resolve-this-computer = This computer
resolve-another-device = Another device
# Whose a version is, put into the messages below as $whose.
resolve-whose-mine = this computer's version
resolve-whose-other = the other device's version
resolve-whose-device = { $device }'s version
# In the sync status's list of conflicts. $day is a date such as "1 Dec".
resolve-set-aside = { $device }'s version from { $day } was set aside.
resolve-same = Both versions were the same, so the copy went to the Trash.
resolve-note-has-all = The note already had everything in the copy, so the copy went to the Trash.
resolve-copy-has-all = The copy had everything in the note and more, so it's the note now.
resolve-note-gone = The note was gone, so its copy is the note now.
resolve-all-done = { $count ->
    [one] Resolved { $count } conflict where nothing would be lost.
   *[other] Resolved { $count } conflicts where nothing would be lost.
}
# Follows the message above.
resolve-all-left = { $count ->
    [one] { $count } needs your choice.
   *[other] { $count } need your choice.
}
# What a notice says after its Undo is pressed.
resolve-undone = Put both versions back.
resolve-kept-both = Kept both. The other version is a note of its own now.
resolve-kept-both-named = Kept both. The other version is now the note { $name }.
resolve-kept = Kept { $whose }. The other is in the Trash.
resolve-kept-parts = Kept the parts you chose. Both earlier versions are in the Trash.
# A banner over a note with a conflict copy, or over the copy, with a Resolve button.
resolve-banner-copy = This is { $whose }, kept when the note changed on two devices.
resolve-banner-note = This note was changed on two devices, and both versions were kept.
resolve-resolve = Resolve
resolve-not-now = Not Now
# $name is the note's name.
resolve-title = Two versions of { $name }
resolve-line = Keep one version, keep both, or tick the parts to keep from each.
resolve-keep-this = Keep This One
resolve-keep-whose = Keep { $whose }
# A part of the text that one version doesn't have.
resolve-not-in-version = Not in this version
resolve-all-chosen = Every part that differs has a choice.
resolve-parts-differ = { $count ->
    [one] { $count } part differs. Tick the side to keep, or both.
   *[other] { $count } parts differ. Tick the side to keep of each, or both.
}
resolve-parts-left = { $left } of { $count } parts that differ still need a choice.
resolve-keep-parts = Keep Chosen Parts
resolve-keep-parts-tip = Tick a side of every part that differs first.
resolve-keep-both = Keep Both
resolve-keep-both-tip = Keeps { $whose } as a note of its own.

## Journal blocks, links and the reading view.

# After renaming a heading that other notes link to.
journal-links-updated = { $count ->
    [one] Updated { $count } link to this heading.
   *[other] Updated { $count } links to this heading.
}
journal-links-undone = Put the heading and its links back.
msg-block-gone = That block isn't in this note anymore.
msg-heading-gone = That heading isn't in this note anymore.
msg-today-already = This is today's note already.
msg-today-open-failed = Couldn't open today's note.
msg-today-add-failed = Couldn't add it to today's note.
# A todo moved to today's daily note.
msg-migrated = Migrated to today's note.
# Beside a bullet: how many other notes link to it.
bullet-links = { $count ->
    [one] { $count } link
   *[other] { $count } links
}
# A link's tooltip when what it points at is gone. $note is the linked note's name.
link-block-gone = That block isn't in { $note } anymore.
link-heading-gone = That heading isn't in { $note } anymore.
# Shown over the note while files are dragged onto it.
drop-to-top = Drop to add to the top of the vault
drop-to-folder = Drop to add to "{ $folder }"
drop-add-failed = Couldn't add { $path }: { $error }
# A pasted picture's file name. $stamp is the date and time, such as "2026-03-05 14.05.09".
pasted-name = Pasted { $stamp }
pasted-failed = Couldn't save the pasted picture: { $error }
# The reading view: the note shown as a page. $name is a linked note's name.
read-open-link = Open { $name }
read-tag-tip = Show notes with this tag
# For screen readers. $name is the picture's description or file name.
read-picture = Picture: { $name }
read-copy-code = Copy the code
read-code-copied = Code copied
read-back = ‹ Back
read-back-tip = Back (Backspace)
read-empty = This note is empty.
read-no-note = There's no note "{ $name }" in this vault.
read-link-refused = Notes doesn't open that kind of link.
# Asked before a link to another app's own kind of address opens (zotero:, obsidian:).
read-link-ask-title = Open this link in another app?
read-link-ask-open = Open
# A check box. $kind is the start of the address, such as zotero.
read-link-ask-always = Always open { $kind }: links
# $name is a file's name.
read-file-refused = Notes doesn't open { $name }. It's outside this vault, or opening it could run it.
# The right-click menu on a misspelled word.
spell-looking = Looking for Suggestions…
spell-none = No Suggestions
spell-add = Add to Dictionary
spell-ignore = Ignore
# Zen mode shows only the note; a bar at the top edge leaves it.
zen-leave = Leave Zen Mode
zen-leave-tip = F12 or Esc
template-read-failed = Couldn't read the template. It may have been moved or deleted.
template-new-failed = Couldn't make the note. Check that you can write to this folder. ({ $error })

## Share Note: a link anyone can read the note at, made by Burrow Bubble.

share-title = Share Note
share-asking = Asking Burrow Bubble…
share-not-paired = This computer isn't paired with Burrow Bubble any more. Pair it in Preferences.
share-by-link = Share by link
share-by-link-line = Anyone with the link can read it
# The switch's tooltip when the server's address only works on this computer.
share-here-only = Only this computer can open this server's address
share-copy-link = Copy Link
share-copied = Copied
share-expires = Link expires
share-never = Never
share-in-days = { $count ->
    [one] In { $count } day
   *[other] In { $count } days
}
# When the link stops working: $date such as "5 Mar", $time such as "14:05".
share-expires-on = On { $date }, { $time }
# Makes a new address for the note; the old one stops working.
share-new-link = New Link
share-new-link-tip = The old link stops working
share-done = Done

## The graph: notes as dots, links as lines between them.

# For screen readers.
graph-image = Graph of the notes and their links
# Show the whole vault, or only this note and what links to it.
graph-vault = Vault
graph-this-note = This Note
# How far from this note: one link away, or two.
graph-one-link = 1 Link
graph-two-links = 2 Links
graph-close = Close the graph (Esc)
# The filter menu's tooltip and its items.
graph-filters = What the graph shows
graph-tags = Tags as Nodes
graph-orphans = Notes Without Links
graph-templates = Templates
graph-daily = Daily Notes
graph-folder-colors = Color by Folder
graph-find = Find a note
graph-none = No notes to show with these filters
graph-open-page = Open on the Graph page
graph-no-links = No links yet

## The / menu: typing / in a note offers blocks to add, each with a short line under it.

slash-h1 = Heading 1
slash-h1-hint = Big section heading
slash-h2 = Heading 2
slash-h2-hint = Medium heading
slash-h3 = Heading 3
slash-h3-hint = Small heading
slash-bullet = Bulleted list
slash-bullet-hint = A simple list
slash-numbered = Numbered list
slash-numbered-hint = A list with numbers
slash-journal = Journal block
slash-journal-hint = Bullets that fold, move and link
slash-todo = Todo
slash-todo-hint = A box to tick
slash-super-todo = Super todo
slash-super-todo-hint = A todo with a due date and priority
slash-quote = Quote
slash-quote-hint = Set a passage apart
slash-code = Code block
slash-code-hint = Code, colored for its language
slash-divider = Divider
slash-divider-hint = A line across the page
slash-link = Link to note
slash-link-hint = Link another note
slash-date = Today's date
slash-date-hint = Insert today's date
# Under a journal bullet: more blocks written under it.
slash-paragraph = Paragraph
slash-paragraph-hint = More words under this bullet
slash-table = Table
slash-table-hint = Rows and columns
# $program is rivet-notes.
cli-settings-failed = { $program }: couldn't save the settings: { $error }

## AI Tools in Preferences: what AI assistants can do in Rivet Notes. Each tool's name, then a
## line about it. A vault is a folder of notes.

tool-list_vaults = List the vaults
tool-list_vaults-about = The vaults Rivet Notes knows, latest first, with each one's folder and how many notes it has.
tool-search = Search notes
tool-search-about = Find notes in a vault by words in their title, path or text, by tag, or both.
tool-open_note = Read a note
tool-open_note-about = A note's Markdown as written, frontmatter included, with its title, tags and todos (each with its line number).
tool-write_note = Write a note
tool-write_note-about = Make a note, or replace a note's whole text, with this Markdown.
tool-tick_todo = Check or uncheck a todo
tool-tick_todo-about = Mark one todo in a note as done, or as not done.

## Keyboard actions: their names in the menus, Quick Actions and the Keyboard page. Title Case.

action-new_note = New Note…
action-new_from_template = New Note from Template…
action-daily_note = Daily Note
action-new_folder = Create New Folder…
action-rename = Rename Note…
action-trash = Move Note to Trash…
# Gives the todo on the cursor's line a todo tag, so it has a due date and priority.
action-super_todo = Make Super Todo
action-insert_template = Insert Template…
# Copies a link to the block (paragraph, list item, heading) the cursor is in.
action-copy_block_link = Copy Block Link
action-bold = Bold
action-italic = Italic
action-strikethrough = Strikethrough
action-inline_code = Inline Code
action-link = Link
action-heading_1 = Heading 1
action-heading_2 = Heading 2
action-heading_3 = Heading 3
action-plain_text = Plain Text
action-bulleted_list = Bulleted List
action-numbered_list = Numbered List
action-todo_list = Todo List
# Ticks or unticks the todo on the cursor's line.
action-tick_todo = Tick Todo
action-quote = Quote
action-code_block = Code Block
action-journal_block = Journal Block
action-reading_view = Reading View
action-graph = Graph
action-switch_panels = Switch Folders and Tags
action-peek = Peek
action-reload = Reload Vault

## The Keyboard page: group headings, and keys that can't be changed.

group-note = Note
group-format = Format
group-journal-blocks = Journal blocks
group-reading-view = Reading view
key-back-forward = Back / forward
keys-mouse-side-buttons = Mouse side buttons
key-close-the-reading-view = Close the reading view
key-back = Back
key-scroll = Scroll
key-scroll-a-page = Scroll a page
key-top-bottom = Top / bottom
key-indent-outdent-a-bullet = Indent / outdent a bullet
key-move-a-bullet-up-down = Move a bullet up / down
key-fold-unfold-a-bullet = Fold / unfold a bullet
key-select-a-bullet = Select a bullet
keys-click-its-dot = Click its dot
key-select-the-bullet-above-below = Select the bullet above / below
key-open-the-selected-bullet-s-menu = Open the selected bullet's menu
keys-shift-f10-or-menu = Shift+F10 or Menu
key-let-go-of-the-selected-bullet = Let go of the selected bullet
key-zoom-into-a-bullet = Zoom into a bullet
keys-ctrl-click-its-dot = Ctrl+click its dot
key-zoom-into-out-of-a-bullet = Zoom into / out of a bullet
key-zoom-out-one-level = Zoom out one level
key-zoom-all-the-way-out = Zoom all the way out
keys-ctrl-esc-or-shift-esc = Ctrl+Esc (or Shift+Esc)
# The / menu's heading, shown in capitals.
slash-blocks = Blocks
# A picture the reading view can't show, in its place. $name is its description or file name.
read-picture-shown = [picture: { $name }]
# For screen readers, on a part of one version. $who is whose version, such as "This computer".
resolve-keep-part = Keep this part from { $who }

## Putting a conflict copy away, when a file can't be changed. $name is a note's file name.

conflict-put-back-failed = Couldn't put { $name } back: { $error }
conflict-trash-failed = Couldn't move { $name } to the Trash: { $error }
conflict-save-failed = Couldn't save { $name }: { $error }
conflict-read-failed = Couldn't read { $name }: { $error }
conflict-rename-failed = Couldn't rename { $name }: { $error }
# Lines both versions share, folded away between the parts that differ.
resolve-same-lines = { $count ->
    [one] { $count } more line the same
   *[other] { $count } more lines the same
}
journal-copied-bullet-link = Copied a link to this bullet.
journal-copied-heading-link = Copied a link to this heading.
journal-copied-block-link = Copied a link to this block.
