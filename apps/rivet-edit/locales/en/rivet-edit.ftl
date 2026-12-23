## The command line: rivet-edit --help, and what it prints. Keep the commands, their options
## and FOLDER, FILE as they are.

help-title = Rivet Edit: a code editor with a file tree, quick open and syntax colors
help-usage = Usage:
# Two lines, each about 45 characters at most.
help-open =
    Open the window: FOLDER as the workspace, FILEs in tabs
    (with nothing given, the last folder)
help-new-window = An empty window (not the last folder)
help-desktop-entry = Add Rivet Edit to the app launcher (for this user)
help-shell-plugin = Run as Rivet Shell's Edit plugin (the shell starts this)
# Two lines. MCP is a protocol's name.
help-mcp =
    Serve text files to AI assistants as tools, over standard
    input and output (MCP), with no window
help-help = This help
help-version = The version
help-keys = In the window: Ctrl+P goes to a file, Shift+Ctrl+P runs a command, Ctrl+O opens a folder.
# After --install-desktop-entry. $path is the launcher entry's file.
cli-added = Added { $path }
cli-window-failed = rivet-edit: couldn't open the window: { $error }
# What --install-desktop-entry refuses to add from a development build.
desktop-dev-launcher = a launcher entry
error-no-program = couldn't find this program: { $error }
error-write = couldn't write { $path }: { $error }

## Keyboard actions: their names in the menus, the command list and the Keyboard page.
## Buttons and menu items are Title Case in English; … means the action asks for more first.

action-new_file = New File
action-open_folder = Open Folder…
action-open_in_new_window = Open in New Window…
action-open_file = Open File…
action-save_as = Save As…
action-search_folder = Search in Folder
action-add_next_match = Add Next Match
action-every_match = Select Every Match
action-cursor_above = Add Cursor Above
action-cursor_below = Add Cursor Below
action-move_lines_up = Move Lines Up
action-move_lines_down = Move Lines Down
action-copy_lines_up = Copy Lines Up
action-copy_lines_down = Copy Lines Down
action-delete_lines = Delete Lines
action-select_line = Select Line
action-expand_selection = Expand Selection
action-shrink_selection = Shrink Selection
action-comment = Comment Out
action-indent = Indent
action-outdent = Outdent
action-line_below = New Line Below
action-line_above = New Line Above
action-suggestions = Suggestions
action-go_to_definition = Go to Definition
action-find_references = Find References
action-rename_symbol = Rename Symbol…
action-format_document = Format Document
action-quick_fix = Quick Fix…
action-word_wrap = Word Wrap
action-line_numbers = Line Numbers
action-status_bar = Status Bar
action-zoom_in = Bigger Code
action-zoom_out = Smaller Code
action-zoom_reset = Usual Code Size
action-fold = Fold
action-unfold = Unfold
action-fold_all = Fold All
action-unfold_all = Unfold All
action-quick_open = Go to File…
action-go_to_line = Go to Line…
action-tab_1 = Go to Tab 1
action-tab_2 = Go to Tab 2
action-tab_3 = Go to Tab 3
action-tab_4 = Go to Tab 4
action-tab_5 = Go to Tab 5
action-tab_6 = Go to Tab 6
action-tab_7 = Go to Tab 7
action-tab_8 = Go to Tab 8
action-tab_9 = Go to Tab 9
action-show_git = Show Git
action-commit = Commit
action-stage_file = Stage This File
action-unstage_file = Unstage This File
action-next_change = Next Change
action-previous_change = Previous Change
action-show_change = Show Change
action-switch_branch = Switch Branch…
action-fetch = Fetch
action-pull = Pull
# Sends this branch's commits to the server.
action-push = Push
# Push, for a branch the server doesn't have yet.
action-publish_branch = Publish Branch
action-about = About Rivet Edit
action-toggle_terminal = Terminal
action-new_terminal = New Terminal
action-close_terminal = Close Terminal
action-terminal_copy = Copy
action-terminal_paste = Paste

## The Keyboard page's groups, and the rows on it that can't change.

group-find = Find
group-cursors-and-lines = Cursors and lines
group-code = Code
group-git = Git
group-terminal = Terminal
# Vim's keys work only while Vim keys are on in Preferences.
group-vim-keys-when-on = Vim keys (when on)
key-another-cursor = Another cursor
keys-alt-click = Alt+click
key-back-to-one-cursor = Back to one cursor
key-delete-to-the-line-s-start-end = Delete to the line's start / end
key-go-to-the-definition-of-the-word-you-click = Go to the definition of the word you click
keys-ctrl-click = Ctrl+click
key-commit-in-the-message = Commit, in the message
key-insert-append-new-line = Insert / append / new line
key-back-to-normal = Back to Normal
keys-esc-or-ctrl = Esc  or  Ctrl+[
key-move = Move
key-to-a-character = To a character
key-delete-change-copy = Delete / change / copy
keys-d-c-y-a-motion-or-dd-cc-yy = d c y + a motion, or dd cc yy
key-inside-around = Inside / around
key-put-undo-redo = Put / undo / redo
key-half-a-page-down-up = Half a page down / up
key-repeat-the-last-change = Repeat the last change
key-select = Select
key-fold-unfold-toggle = Fold, unfold, toggle
key-fold-all-unfold-all = Fold all, unfold all
key-search = Search
key-definition-references-what-it-is = Definition, references, what it is
key-save-close-a-line = Save, close, a line
key-replace = Replace

## The menus. Buttons and menu items are Title Case in English.

menu-file = File
menu-open-recent = Open Recent
# In Open Recent, before anything was opened.
menu-nothing-yet = Nothing yet
menu-edit = Edit
menu-view = View
menu-go = Go
menu-git = Git
menu-help = Help

## The window: toolbar, sidebar, tabs and the status bar.

# Over the window while a file is dragged onto it.
drop-to-open = Drop to open
toolbar-menu = Menu
toolbar-sidebar = Sidebar
# A tooltip: a button's words, then its keys.
tip-keys = { $words } ({ $keys })
# The box at the top that opens the file picker. $workspace is the open folder's name.
goto-file-in = Go to a file in { $workspace }…
goto-file = Go to a file…
side-files = Files
side-search = Search
side-git = Git
# The Git tab, for screen readers, while files have changed.
side-git-changed = { $count ->
    [one] Git, { $count } changed
   *[other] Git, { $count } changed
}
side-listing = Listing files…
side-files-cut = Showing the first { $count } files
# For screen readers: the empty room under the file tree, which has its own menu.
side-space-below = Space below the files
side-file-tip = Click to preview · double-click or Ctrl+click to keep open
tab-not-saved = Not saved yet
# A tab opened from a single click, replaced by the next file you click.
tab-preview = A preview: double-click to keep it open
# For screen readers: the code.
editor-name = Editor
# For screen readers: the mark beside lines Git sees changed.
git-changed-lines = Changed lines
status-branch = Git branch { $branch }
status-branch-tip = Current Git branch. Click to switch.
status-problems-tip = Hover a wavy underline to read the problem
status-lang-detected = Detected from the file. Click to change.
status-lang-set = Set by you. Click to change.
status-indent-tip = Indentation for this file. Click to change.
# Where the cursor is: Ln for its line, Col for its column.
# Line and column numbers are written as they are, without a thousands separator.
status-line-col = Ln { $line }, Col { $col }
status-cursors = { $count } cursors
status-cursors-tip = Esc returns to one cursor

## The start page, when no file is open.

start-go-to-file = Go to a file
start-open-folder = Open a folder
start-open-another-folder = Open another folder
start-open-file = Open a file
start-new-file = New file
start-run-command = Run a command
start-preferences = Preferences
# Under the app's name. $workspace is the open folder's name.
start-workspace = { $count ->
    [one] { $workspace } · { $count } file
   *[other] { $workspace } · { $count } files
}
start-line = A lightweight code editor

## Questions before something happens.

ask-save-title = Save changes to { $name }?
ask-save-line = Your changes will be lost if you don't save them.
ask-save = Save
ask-dont-save = Don't Save
ask-cancel = Cancel
ask-quit-title = Quit with changes not saved?
ask-save-all = Save All
ask-quit-anyway = Quit Anyway
ask-close-terminal-title = Close this terminal while { $what } is running?
ask-close-terminal-line = It will be stopped.
ask-quit-running-title = Quit while { $what } is running?
ask-quit-running-line = Everything running in the terminal will be stopped.
# Replace in files, from the Search tab.
ask-replace-title = { $files ->
    [one] { $matches ->
        [one] Replace { $matches } match in { $files } file?
       *[other] Replace { $matches } matches in { $files } file?
    }
   *[other] Replace { $matches } matches in { $files } files?
}
ask-replace = Replace
ask-replace-line = Open files change in their tabs; the others are saved now.
ask-new-file = New File
ask-create = Create
# $folder is where the file goes. Keep src/new.rs as it is.
ask-new-file-line = In { $folder }. A path like src/new.rs makes its folders too.
ask-new-folder = New Folder
# Keep a/b as it is.
ask-new-folder-line = In { $folder }. Type a/b to create both.
ask-folder-name = Folder name
ask-rename = Rename
ask-rename-line = A new name for { $path }. Tabs open on it keep working.
ask-new-name = New name
# Renaming a name in the code (a function, a variable) everywhere it's used.
ask-rename-symbol-title = Rename { $name }
ask-rename-symbol-line = Every use the language server finds changes, after you see them.
# Before a rename in the code is made: how much it changes.
ask-edits = { $files ->
    [one] { $changes ->
        [one] { $changes } change in { $files } file.
       *[other] { $changes } changes in { $files } file.
    }
   *[other] { $changes } changes in { $files } files.
}
# A second sentence after ask-edits, for files that weren't open.
ask-edits-opening = { $count ->
    [one] { $count } of them opens in new tabs, unsaved.
   *[other] { $count } of them open in new tabs, unsaved.
}
ask-discard-one-title = Discard the changes to { $name }?
ask-discard-one-line = It goes back to its staged version. This can't be undone.
ask-discard-changes = Discard Changes
# A file Git doesn't track yet, so discarding deletes it.
ask-delete-untracked-title = Delete { $name }?
ask-delete-untracked-line = Git doesn't track it yet, so it can't be recovered.
ask-delete-file = Delete File
ask-discard-many-title = Discard the changes to { $count } files?
ask-discard-many-line = They go back to their staged versions. This can't be undone.
# $tracked files go back; $untracked new files are deleted.
ask-discard-mixed-line = { $untracked ->
    [one] { $tracked } go back to their staged versions and { $untracked } new file is deleted.
   *[other] { $tracked } go back to their staged versions and { $untracked } new files are deleted.
}
ask-discard-all = Discard All
ask-trash-title = Move { $name } to the Trash?
ask-trash-folder-line = The folder and everything in it. You can restore it from the Trash.
ask-trash-file-line = You can restore it from the Trash. Its tab closes unless it has unsaved changes.
ask-trash = Move to Trash
msg-make-failed = Couldn't make { $path }: { $error }

## Messages at the bottom of the window, and the file chooser's titles.

# A new file's tab before it's saved.
untitled = Untitled
# The Burrow Bubble sync status in screenshots: what syncs.
sync-sample = this app's settings
chooser-open-file = Open File
chooser-open-folder = Open Folder
chooser-open-folder-new-window = Open Folder in New Window
chooser-save-as = Save As
msg-no-folder = There's no folder { $path }
msg-open-failed = Couldn't open { $path }: { $error }
msg-saved = Saved { $name }
msg-save-failed = Couldn't save { $path }: { $error }
msg-window-failed = Couldn't open a window: { $error }
msg-changed-on-disk = { $name } changed on disk. Saving here will overwrite that change.

## The language server: the program that knows a language (rust-analyzer, pyright…) and gives
## suggestions, errors, renames and fixes. $lang is a language's name, $server a program's.

lsp-rename-needs-server = Renaming needs a language server for this file
lsp-cant-rename = The language server for { $lang } can't rename
lsp-cursor-on-name = Put the cursor on a name first
lsp-format-needs-server = Formatting needs a language server or a formatter plugin for this file
plugin-format-no-text = The formatter gave back no text
plugin-format-file-changed = The file changed while formatting. Try again.
plugin-format-already = Already formatted
plugin-format-done = Formatted
plugin-format-saved-without = Saved without formatting. { $reason }
lsp-cant-format = The language server for { $lang } can't format
lsp-fix-needs-server = Quick fixes need a language server for this file
lsp-no-fixes = The language server for { $lang } has no quick fixes
# $fix is the fix's title, from the language server.
lsp-fix-no-changes = { $fix } has no changes to make
lsp-failed = The language server couldn't do that
# $said is what the language server said, in its own words.
lsp-failed-said = The language server couldn't do that: { $said }
lsp-nothing-to-rename = Nothing to rename for { $name }
ask-rename-symbol-confirm = Rename { $old } to { $new }?
lsp-changed-formatting = The file changed while formatting. Try again.
lsp-already-formatted = Already formatted
lsp-formatted = Formatted
lsp-no-fixes-here = No quick fixes here
lsp-changed-meantime = The file changed in the meantime. Try again.
lsp-changed-files = Changed { $count } files. Save them to keep the changes.
# In the status bar's tooltip.
lsp-ready = { $server } gives the suggestions and errors
lsp-starting = { $server } is starting
lsp-none = No language server
# $why says why the language server stopped.
lsp-failed-why = { $why }. Suggestions come from the file's own words.
# $server is what to install, such as "rust-analyzer (rustup component add rust-analyzer)".
lsp-install = For suggestions and errors in { $lang }, install { $server }. Until then, suggestions come from the file's own words.
# Which of a function's forms is showing, such as "2 of 3".
sig-count = { $at } of { $count }
diag-errors = { $count ->
    [one] { $count } error
   *[other] { $count } errors
}
diag-warnings = { $count ->
    [one] { $count } warning
   *[other] { $count } warnings
}

## The code's right-click menu, and going to definitions and uses.

context-show-what = Show What It Is
context-cut = Cut
context-copy = Copy
context-paste = Paste
context-select-all = Select All
# $words are the first words of what's selected.
context-search-folder-for = Search the Folder for “{ $words }”
context-search-folder = Search the Folder
msg-nothing-to-paste = Nothing to paste
# $name is a name in the code: a function, a type, a variable.
nav-definitions = Definitions of { $name }
nav-no-definition = No definition found for { $name }
nav-uses = Uses of { $name }
nav-nothing-found = Nothing found for { $name }
nav-looking = Looking for { $name }…
nav-looking-uses = Looking for uses of { $name }…
nav-no-server-searching = No language server: searching the folder for { $name }
nav-nowhere-back = Nowhere to go back to
nav-nowhere-forward = Nowhere to go forward to
nav-looking-folder = Looking for { $name } in the folder…
nav-no-server = No language server to ask
nav-nothing-here = Nothing to show here
# For screen readers: the arrow beside a block of code that folds it away.
fold-fold = Fold
fold-unfold = Unfold

## Find in the file (Ctrl+F) and Search in the folder (the sidebar's Search tab).

find-hint = Find
find-replace = Replace
find-previous = Previous (Shift+Enter)
# $keys are the person's own keys for it, such as Shift+F3.
find-previous-keys = Previous (Shift+Enter, { $keys })
find-next = Next (Enter)
find-next-keys = Next (Enter, { $keys })
find-match-case = Match case
find-whole-words = Whole words
find-regex = Regular expression
# What's typed isn't a valid regular expression.
find-not-valid = Not valid
find-no-results = No results
# Which match the cursor is on: "3 of 12".
find-at = { $at } of { $count }
find-found = { $count } found
find-close = Close (Esc)
find-replace-one-tip = Replace this one and go to the next (Enter)
find-replace-all = Replace All
find-replaced = Replaced { $count }
search-replace-in-files = Replace in files
search-hint = Search
# Searching one folder only. $folder is its path in the workspace.
search-in-folder = In { $folder }/
search-every-folder = Search Every Folder
search-every-folder-tip = Search every folder
search-searching = Searching…
search-type = Type to search every file in the folder
search-open-folder = Open a folder to search it
# $more is 1 when the search stopped early, so there are more results than it says.
search-summary = { $more ->
    [1] { $files ->
        [one] { $count }+ results in { $files } file
       *[other] { $count }+ results in { $files } files
    }
   *[0] { $count ->
        [one] { $count } result in { $files } file
       *[other] { $files ->
            [one] { $count } results in { $files } file
           *[other] { $count } results in { $files } files
        }
    }
}
# For screen readers: one result. $text is the line's words.
search-hit = Line { $line }: { $text }
# $files are the files that couldn't change, by name.
search-replaced-failed = Replaced { $count }; couldn't change { $files }

## The file tree's right-click menu.

tree-open = Open
tree-new-file = New File…
tree-new-folder = New Folder…
tree-rename = Rename…
tree-trash = Move to Trash…
tree-copy-path = Copy Path
tree-copy-relative-path = Copy Relative Path
tree-search-here = Search in This Folder
tree-open-in-files = Open in File Manager
tree-show-in-files = Show in File Manager
tree-terminal = Open Terminal Here
terminal-hide = Hide Terminal
# Stands in for a program's name in the questions about a terminal.
terminal-a-program = a program
tree-new-window = Open in New Window
tree-collapse-all = Collapse All Folders
tree-reload = Reload Files
# In screenshots, which never copy or open anything.
tree-would-copy = Would copy { $path }
tree-would-open = Would open { $path }
tree-would-open-workspace = Would open the workspace
tree-files-failed = Couldn't open the file manager: { $error }
tree-copied = Copied { $text }
tree-no-slash = A name can't have / in it
tree-taken = There's already a { $name } there
tree-renamed = Renamed to { $name }
tree-rename-failed = Couldn't rename: { $error }
tree-trashed = Moved { $name } to the Trash
tree-trashed-kept = Moved { $name } to the Trash. Tabs with unsaved changes stay open.
tree-trash-failed = Couldn't move it to the Trash: { $error }

## Vim keys, when they're on. Normal, Insert and the keys (i, v, V, :, d, w…) are Vim's own:
## keep the keys as they are.

vim-tip = Vim keys: Esc for Normal, i for Insert, v or V to select, : for commands
vim-cmd-hint = Enter runs it · Esc cancels
vim-search-hint = Enter searches · Esc cancels
# What a half-typed command waits for, beside the keys typed so far.
vim-wait-count = a count: now a motion or command
vim-wait-delete = delete: a motion (w, $, j…), iw, i( …, or d for the line
vim-wait-change = change: a motion, iw, i" …, or c for the line
vim-wait-copy = copy: a motion, iw, i( …, or y for the line
vim-wait-indent = indent: a motion, or > for the line
vim-wait-outdent = outdent: a motion, or < for the line
vim-wait-inside = inside: w, ", ', (, {"{"}, [, <
vim-wait-around = around: w, ", ', (, {"{"}, [, <
vim-wait-g = g: g for the top, J to join without a space
vim-wait-find = to the next character you type
vim-wait-replace = replace with the character you type
vim-wait-z = z: z to bring the line into view
vim-wait-find-to = to the character you type
vim-wait-cancel = Esc cancels

## Git, in the status bar while it works, then what it did. $name is a file's name.

git-doing-init = Creating a repository…
git-doing-stage = Staging…
git-doing-unstage = Unstaging…
git-doing-discard = Discarding changes…
git-doing-commit = Committing…
git-doing-undo-commit = Undoing the last commit…
git-doing-switch = Switching branch…
git-doing-fetch = Fetching…
git-doing-pull = Pulling…
git-doing-push = Pushing…
git-doing-sync = Syncing…
git-did-init = Created a Git repository
git-did-stage = Staged { $name }
git-did-stage-files = Staged { $count } files
git-did-unstage = Unstaged { $name }
git-did-unstage-files = Unstaged { $count } files
git-did-stage-all = Staged every change
git-did-unstage-all = Unstaged everything
git-did-discard = Discarded the changes to { $name }
git-did-discard-files = Discarded the changes to { $count } files
# $message is the commit message's first line.
git-did-amend = Amended the last commit: { $message }
git-did-commit = Committed: { $message }
git-did-undo-commit = Undid the last commit. Its changes are staged.
# After switching branch: the branch you're on now.
git-did-switch = On { $branch }
git-did-create-branch = Created branch { $branch } and switched to it
git-did-fetch = Fetched
git-did-pull = Pulled
git-did-push = Pushed
git-did-sync = Synced

## The Git panel in the sidebar.

# The three lists' headings, written in capitals like the sidebar's other headings.
git-list-conflicts = MERGE CHANGES
git-list-staged = STAGED CHANGES
git-list-changes = CHANGES
git-looking = Looking for a repository…
git-no-repo = This folder isn't a Git repository yet.
git-init = Initialize Repository
git-init-tip = Runs git init in this folder
git-reading = Reading the status…
git-branch-tip = On { $branch }, tracking { $upstream }. Click to switch branch.
git-branch-tip-local = On { $branch }, not pushed to a remote yet. Click to switch branch.
git-working = Working…
git-publish-tip = Publish: push this branch to the remote
# $behind and $ahead are how many commits come down and go up; 0 shows no number.
git-sync-tip = Sync: { $behind ->
        [0] pull
       *[other] pull { $behind }
    }, then { $ahead ->
        [0] push
       *[other] push { $ahead }
    }
git-more = More Git commands
git-fetch = Fetch
git-pull = Pull
git-push = Push
git-publish = Publish Branch
git-switch-branch = Switch Branch…
git-stage-all-changes = Stage All Changes
git-unstage-all = Unstage All
git-discard-all-changes = Discard All Changes…
git-amend = Amend Last Commit
git-undo-commit = Undo Last Commit
git-message-amend = Message (leave empty to keep the last one)
git-message = Message (Ctrl+Enter to commit on { $branch })
git-commit = Commit
git-commit-all = Commit All
git-resolve-first = Resolve the merge conflicts first
git-commit-all-tip = Nothing is staged, so this stages every change, then commits
git-commit-tip = Commits what's staged (Ctrl+Enter in the message)
git-no-changes = No changes.
git-unstage-all-tip = Unstage all
git-stage-all-tip = Stage all changes
git-discard-all-tip = Discard all changes…
git-resolve-all-tip = Mark all resolved (stages them)
# $change is one of the change words (Renamed, Copied); $from the file's old path.
git-renamed-from = { $change } (from { $from })
git-unstage = Unstage
git-stage = Stage
git-resolve-tip = Mark resolved (stages it)
git-delete-untracked-tip = Delete this untracked file…
git-discard-tip = Discard changes…
git-open-file = Open File
git-delete-file = Delete File…
git-discard-changes = Discard Changes…
git-and-more = and { $count } more
git-is-deleted = { $path } is deleted
git-nothing-to-commit = There's nothing to commit
git-write-message = Write a message for the commit first
git-not-repo = This folder isn't a Git repository
git-not-in-repo = This file isn't in the folder's Git repository
git-staged-saved = Staged the saved file. Unsaved edits aren't included.
git-no-changes-file = No changes in this file
git-next-change = Next change
git-previous-change = Previous change

## The change peek: one change in the gutter, opened to compare it with the staged lines.

git-hunk-added = { $count ->
        [one] { $count } new line
       *[other] { $count } new lines
    }
git-hunk-deleted = { $count ->
        [one] { $count } line deleted
       *[other] { $count } lines deleted
    }
git-hunk-changed = { $count ->
        [one] { $count } line changed
       *[other] { $count } lines changed
    }
git-hunk-at = Change { $at } of { $count }
# $what is one of the three above.
git-hunk-since-staged = { $what }, since staged
git-revert = Revert
git-revert-tip = Restores the staged lines. Ctrl+Z undoes this.
git-stage-hunk-tip = Stages only this change
git-did-stage-hunk = Staged the change

## Preferences. The pages' names beside Appearance, AI Tools, Keyboard and About, which come
## from rivet-look.

page-editor = Editor
page-window = Window
page-appearance-about = Light or dark, the accent, text size and icons
page-editor-about = How code looks, and how typing and indenting work
page-window-about = What the window shows, and your recent folders
page-cloud-about = Your Burrow, and what syncs with it
page-tools-about = What AI assistants can use, and when they ask
page-plugins = Plugins
page-plugins-about = What plugins add to Edit, and which are on
page-keyboard-about = Keys and what they do
about-line = A lightweight code editor for folders and files.
prefs-icons = Icons
prefs-icon-theme = Icon theme
prefs-icons-rivet = Rivet's own
prefs-icons-desktop = Desktop icon theme
prefs-file-icons = Files and folders
prefs-file-icons-typed = By type, in color
prefs-file-icons-theme = From the icon theme
prefs-file-icons-hint = By type gives each kind of file its own colored icon, tinted toward your accent.
prefs-color-theme = Color theme
prefs-code-colors = Code colors
prefs-code-colors-follow = Follow the app's colors
prefs-code-colors-hint = Changes only the code, not the tabs or sidebar.
prefs-text = Text
prefs-font = Font
# $font is the system's monospace font, as in "System (JetBrains Mono)".
prefs-font-system = System ({ $font })
prefs-size = Size
prefs-line-height = Line height
prefs-line-height-tip = 1.00× is the font's own spacing; 1.50× adds half a line
prefs-formatting = Formatting
prefs-format-on-save = Format on save
prefs-format-on-save-hint = Uses a formatter plugin for the file's language, from the Plugins page.
prefs-indentation = Indentation
prefs-detect-indent = Follow each file's own indentation
prefs-detect-indent-hint = Matches tabs or spaces, and their width, to each file you open.
prefs-indent-with = Otherwise indent with
prefs-spaces = Spaces
prefs-tabs = Tabs
prefs-tab-size = Tab size
prefs-suggestions = Suggestions and errors
prefs-autocomplete = Suggest as you type
prefs-autocomplete-hint = Enter or Tab inserts a suggestion; Esc closes the list.
# $keys is the shortcut that opens suggestions, as in Ctrl+Space.
prefs-autocomplete-hint-keys = Press { $keys } for suggestions any time. Enter or Tab inserts one; Esc closes the list.
prefs-lsp = Use language servers
prefs-lsp-hint = Underlines errors and gives smarter suggestions with each language's installed server.
prefs-keys = Keys
prefs-vim = Vim keys
# Normal, Insert and Visual are Vim's mode names; keep them as they are.
prefs-vim-hint = Normal, Insert and Visual modes; the Keyboard page lists every key.
prefs-layout = Layout
prefs-wrap = Wrap long lines
prefs-line-numbers = Line numbers
prefs-show = Show
prefs-menubar = Menu bar
prefs-menubar-hint = When off, the menus move into the menu button at the top left.
prefs-menubar-hint-keys = When off, the menus move into the menu button at the top left. { $keys } turns it on or off.
prefs-sidebar = Sidebar (files, search and Git)
prefs-sidebar-hint = { $keys } shows or hides it.
prefs-statusbar = Status bar
prefs-recent = Recent folders and files
prefs-recent-none = None yet.
prefs-recent-count = { $count } shown on the start page.
prefs-recent-clear = Clear List
cloud-why = Pair this computer with your Burrow to keep Edit's settings the same on every computer.
cloud-settings = Keeps Edit's look, fonts and keys the same on every paired computer.

## The quick panel (Ctrl+Shift+P): each command's group, then its name.

quick-group-file = File
quick-new-file-in-the-workspace = New File in the Workspace…
quick-new-window = New Window
quick-open-folder-by-path = Open Folder by Path…
quick-open-file-by-path = Open File by Path…
quick-close-tab = Close Tab
quick-group-go = Go
quick-show-what-it-is-hover = Show What It Is (Hover)
quick-back = Back
quick-forward = Forward
quick-group-edit = Edit
quick-group-view = View
quick-menu-bar = Menu Bar
quick-group-theme = Theme
quick-follow-system = Follow System
quick-light = Light
quick-dark = Dark
quick-group-editor = Editor
quick-color-theme = Color Theme…
quick-change-language = Change Language…
quick-vim-keys = Vim Keys
quick-format-on-save = Format on Save
quick-indentation = Indentation…
quick-convert-indentation-to-spaces = Convert Indentation to Spaces
quick-convert-indentation-to-tabs = Convert Indentation to Tabs
quick-group-app = App
quick-group-workspace = Workspace
quick-group-plugin = Plugin
quick-group-git = Git
quick-sync-pull-then-push = Sync (Pull, then Push)
quick-group-recent = Recent
quick-group-language = Language
# The group of the choices for what the Tab key types.
quick-group-tab-key = Tab key
quick-group-width = Width
# Branch lists: a branch on a remote, a branch here, and a new branch to create.
quick-group-remote = Remote
quick-group-branch = Branch
quick-group-new = New
# $path is a folder, as in "Open ~/code/rivet".
quick-open-recent = Open { $path }
quick-indent-now-tabs = Indentation is now tabs
quick-indent-now-spaces = Indentation is now spaces
quick-indent-matches = The indentation already matches
quick-git-busy = Git is still working. Try again in a moment.
quick-open-folder-first = Open a folder first
quick-open-folder-first-keys = Open a folder first ({ $keys })
quick-listing = Listing the folder's files…
quick-files-none = No matching files
quick-files-hint = Go to a file…
quick-commands-hint = Type a command or option…
quick-commands-none = No matching commands
quick-follow-app-colors = Follow the App's Colors
quick-themes-hint = Choose an editor color theme…
quick-themes-none = No matching themes
quick-fixes-hint = Quick fixes and refactorings
quick-nothing-matches = Nothing matches
# $language is the language found, as in "Auto-detect (Rust)".
quick-lang-auto = Auto-detect ({ $language })
quick-lang-plain = Plain Text
quick-lang-hint = Show this file as…
quick-lang-none = No matching languages
quick-indent-spaces = Indent Using Spaces
quick-indent-tabs = Indent Using Tabs
quick-tab-size = Tab Size: { $width }
quick-spaces = Spaces: { $width }
quick-detect-tabs = Detect From the File (tabs)
quick-detect-spaces = Detect From the File ({ $width } spaces)
quick-detect-none = Detect From the File (not indented yet)
quick-indent-hint = Indentation for this file…
quick-create-branch = Create Branch “{ $branch }” Here
quick-branches-reading = Reading the branches…
quick-branches-none = No matching branches. Type a name to create one.
quick-branches-hint = Switch to a branch, or type a new one's name…
quick-line = Line { $line }
quick-line-hint = A line number, 1 to { $lines }…
quick-line-none = Type a number
quick-as-workspace = As the workspace
quick-as-workspace-new-window = As the workspace of a new window
quick-browse-file = A file to open… (type a path)
quick-browse-folder = A folder to open… (type a path)
quick-browse-folder-new-window = A folder to open in a new window… (type a path)
quick-browse-none = Nothing here matches

## The quick panel's key legend, as in "Up/Down choose · Enter open · Esc close". Each word
## follows its key and says what the key does; keep them short and lowercase.

legend-choose = choose
legend-open = open
legend-close = close
legend-run = run
legend-preview = preview
# Enter picks the highlighted one.
legend-choose-one = choose
# Esc puts the color theme you had back.
legend-keep-current = keep the current one
legend-apply = apply
legend-go-there = go there
legend-switch = switch
legend-go = go
legend-fill-in = fill in
legend-open-or-go-in = open or go in

## How long ago a branch last changed, in the branch list.

ago-now = a moment ago
ago-minutes = { $count ->
        [one] { $count } minute ago
       *[other] { $count } minutes ago
    }
ago-hours = { $count ->
        [one] { $count } hour ago
       *[other] { $count } hours ago
    }
ago-days = { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }
ago-months = { $count ->
        [one] { $count } month ago
       *[other] { $count } months ago
    }
ago-years = { $count ->
        [one] { $count } year ago
       *[other] { $count } years ago
    }

## A quick fix's kind, under its title. These follow the language server's own kinds.

fix-kind-quickfix = Quick fix
fix-kind-extract = Extract
fix-kind-inline = Inline
fix-kind-refactor = Refactor
fix-kind-organize-imports = Organize imports
fix-kind-source = Source

## AI Tools in Preferences: what AI assistants can do in Rivet Edit. Each tool's name, then a
## line about it.

tool-open_file = Open a file
tool-open_file-about = A text file's text as it is on disk, every space kept, so a part of it can be given to edit_apply_edit.
tool-apply_edit = Apply an edit
tool-apply_edit-about = Replace exact text in a file and save it.
tool-save = Save a file
tool-save-about = Write a file whole with this text, making its folders.

## The start page's two column headings, written in capitals like the sidebar's.

start-heading = START
start-recent-heading = RECENT

## Odds and ends: Find's broken pattern, the language names that are words, the shell plugin.

# When the regular expression can't be read and the reason has no words of its own.
find-bad-pattern = not a valid expression
# The language of a .ini, .conf or .cfg file in the status bar.
lang-config = Config
lang-plain = Plain text
lang-text = Text
# The shell plugin: Rivet Edit's menu on Rivet Shell's panel.
shell-no-recent-yet = No recent folders yet: open one in Rivet Edit
shell-no-recent = No recent folders
shell-recent = { $count ->
        [one] { $count } recent folder
       *[other] { $count } recent folders
    }

## Why a file can't be opened, after "Couldn't open NAME:". Lowercase, as they continue a line.

open-too-big-to-read = it's over 20 MB
open-not-text = it isn't a text file
open-not-utf8 = it isn't UTF-8 text
open-too-big = it's over 8 MB, more than Rivet Edit can open for now
open-too-long = it has over 200,000 lines, more than Rivet Edit can open for now
# Why a file couldn't go to the Trash, after "Couldn't move NAME to the Trash:".
trash-other-disk = it's on another disk than the Trash

## Vim keys: messages on the command line, as Vim says them.

# $pattern is what was searched for.
vim-not-found = Pattern not found: { $pattern }
vim-not-found-bare = Pattern not found
vim-no-search = No previous search
vim-substitutions = { $count ->
        [one] { $count } substitution
       *[other] { $count } substitutions
    }
# $command is what was typed after the colon.
vim-not-command = Not an editor command: { $command }
vim-bad-pattern = Bad pattern: { $pattern }

## A language server that couldn't help. $server is its program's name, as in rust-analyzer.

lsp-not-installed = { $server } isn't installed
lsp-start-failed = { $server } couldn't start: { $error }
lsp-stopped = { $server } stopped
lsp-couldnt-start = { $server } couldn't start
lsp-refused = { $server } refused to start
