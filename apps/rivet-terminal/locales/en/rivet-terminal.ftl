### Rivet Terminal's words. English is the source.

## Command line

# The --help text. Keep the commands, options, DIR, PROGRAM, ARGS and key names as they are, and line the descriptions up in the same column.
help =
    Rivet Terminal: a terminal with tabs and split panes, in your desktop's colors

    Usage:
      rivet-terminal                    Open a window with your shell
      rivet-terminal -d, --directory DIR
                                        Start in DIR
      rivet-terminal -e PROGRAM [ARGS...]
                                        Run PROGRAM instead of the shell (everything after -e)
      rivet-terminal --separate         Open a window that doesn't join the Rivet Terminal already
                                        running (its tabs and panes can't move to the others)
      rivet-terminal mcp                Serve its tools to AI assistants, on standard input and output
      rivet-terminal --install-desktop-entry
                                        Add Rivet Terminal to the app launcher (for this user)
      rivet-terminal -h, --help         This help
      rivet-terminal -V, --version      The version

    In the window: Ctrl+Shift+T a new tab, Ctrl+Shift+Enter a new pane, Ctrl+Shift+P every command.
# Printed after adding the launcher entry. $path is the file.
cli-added = Added { $path }
# An option the program doesn't know. Keep --help.
cli-unknown = unknown option { $option } (see --help)
# $error is the system's reason, in English. Follows "rivet-terminal: ".
error-find-program = couldn't find this program: { $error }
# $path is a file; $error is the system's reason.
error-settings = couldn't save the settings: { $error }
error-write = couldn't write { $path }: { $error }
error-window = couldn't open the window: { $error }

## Tabs and panes

# A tab or pane with no title of its own.
term-fallback = Terminal
# Read by screen readers: one pane of several. $number counts from 1.
pane-name = Terminal, pane { $number } of { $total }
# Shown at the bottom of a pane whose program has finished.
program-ended = The program ended
# Stands in for a program's name in the questions below ("while a program is running").
a-program = a program
# Read by screen readers: the grip that moves a pane.
move-pane = Move Pane
# Tooltip on that grip.
move-pane-tip = Drag onto another pane to swap them, or out of the window to move it
# A short note when Copy has nothing to copy.
select-first = Select some text first
# A short note after the arrangement of panes changes. $name is a layout such as Grid.
layout-flash = Layout: { $name }
# Tooltip on the + button. Keep the key names.
new-tab-tip = New tab (Ctrl+Shift+T)
# Tooltip on the layout button. $name is the current layout.
layout-tip = Layout: { $name } (Ctrl+Shift+L for the next)
# Tooltip on the split button.
new-pane-tip = New pane beside this one (Ctrl+Shift+Enter)
# Shown while files are dragged over the window.
drop-to-paste = Drop to paste the path
# A note when settings couldn't sync with Burrow Bubble.
sync-failed = Settings didn't sync.
# The button on that note; it opens Preferences.
sync-fix = Preferences…

## Menus

# Name of the single button that holds all the menus.
menu-menu = Menu
menu-file = File
menu-edit = Edit
menu-view = View
menu-help = Help
# Submenu of arrangements of panes.
menu-layout = Layout
menu-find = Find…
# Text back to its normal size.
menu-usual-size = Usual Size
menu-hide-menu-bar = Hide Menu Bar
menu-show-menu-bar = Show Menu Bar
menu-about = About Rivet Terminal
# Puts the pane in a window of its own.
menu-detach-pane = Detach Pane
# Submenu listing the other windows.
menu-move-pane-to = Move Pane To
menu-detach-tab = Detach Tab
# Submenu listing the other windows.
menu-move-tab-to = Move Tab To

## Find bar

# Placeholder in the search field. "Scrollback" is the earlier output you can scroll up to.
find-hint = Find in the scrollback
# Beside the search field when nothing matches. Very short.
find-none = None
find-older-tip = Older (Enter)
find-newer-tip = Newer (Shift+Enter)
find-close-tip = Close (Esc)

## Questions before closing

# $what is the running program's name, or "a program" (a-program).
close-pane-title = Close this pane while { $what } is running?
close-pane-line = It will be stopped.
close-tab-title = Close this tab while { $what } is running?
close-tab-line = Everything running in its panes will be stopped.
close-window-title = Close this window while { $what } is running?
close-window-line = Everything running in it will be stopped.
quit-title = Quit while { $what } is running?
quit-line = Everything running in the window will be stopped.
quit-line-all = Everything running in every window will be stopped.

## All Commands and the theme chooser

# Small label beside a command: moving around.
quick-group-go = Go
# Small label beside a command.
quick-group-layout = Layout
# Small label beside a command.
quick-group-theme = Theme
# Small label beside a command.
quick-group-app = App
# $name is another window's name.
quick-move-pane-to = Move Pane To { $name }
# Swaps the pane with the next one.
quick-move-pane-forward = Move Pane Forward
quick-move-pane-back = Move Pane Back
# A switch: selecting text copies it.
quick-copy-on-select = Copy on Select
quick-color-theme = Color Theme…
quick-follow-system = Follow System
quick-light = Light
quick-dark = Dark
# Placeholder in the command search field.
quick-hint = Run a command…
quick-empty = No matching commands
# Key legend under the list. Keep key names.
quick-legend = Up/Down choose   ·   Enter run   ·   Esc close
themes-hint = Choose a color theme for the terminal…
themes-empty = No matching themes
# Key legend under the themes.
themes-legend = Up/Down preview   ·   Enter choose   ·   Esc keep the current one
# The first choice in the theme list: use the app's own colors.
theme-follow-app = Follow the App's Colors

## Keyboard page

# A card of keys.
group-tabs-and-panes = Tabs and panes
# A card of keys.
group-text = Text
action-next_layout = Next Layout
# Shows only the focused pane, or all again.
action-zoom_pane = Zoom Pane
action-copy = Copy
action-paste = Paste
action-find = Find in Scrollback
# Forgets the earlier output.
action-clear_scrollback = Clear Scrollback
action-scroll_line_up = Scroll Up a Line
action-scroll_line_down = Scroll Down a Line
action-scroll_page_up = Scroll Up a Page
action-scroll_page_down = Scroll Down a Page
action-scroll_top = Scroll to the Top
action-scroll_bottom = Scroll to the Bottom
action-zoom_in = Bigger Text
action-zoom_out = Smaller Text
action-zoom_reset = Usual Text Size
# Opens the search over every command.
action-quick_actions = All Commands
action-color_theme = Color Theme…
# A row on the Keyboard page.
key-open-a-link = Open a link
# Keys for that row. Keep Ctrl.
keys-ctrl-click = Ctrl+click
key-select-a-word-a-line = Select a word / a line
keys-double-triple-click = Double / triple click

## Preferences

# A page in Preferences.
prefs-terminal = Terminal
# A page in Preferences.
prefs-behavior = Behavior
# Under the Appearance page's title.
prefs-appearance-about = Light or dark, the accent, text size and the menu bar
prefs-terminal-about = The terminal's colors, font and cursor
prefs-behavior-about = What runs in a new tab, the scrollback, and closing
# "Burrow" is what Burrow Bubble calls your server. "Burrow" is a name: keep it as it is, capitalized.
prefs-cloud-about = Your Burrow, and what syncs with it
prefs-keyboard-about = Click a row to change its keys
# Card title.
section-window = Window
# Checkbox.
menu-bar = Menu bar
# Under the checkbox.
menu-bar-hint = When it's hidden, its menus fold into the menu button. Ctrl+Shift+M shows or hides it.
# Card title.
section-colors = Colors
# Label beside the list of themes.
color-theme = Color theme
# The choice meaning: no theme, use the app's colors.
follow-app-colors = Follow the app's colors
# Heading in capitals above the dark themes.
themes-dark = DARK
# Heading in capitals above the light themes.
themes-light = LIGHT
# Checkbox.
bold-bright = Bold text in the bright colors
# Card title.
section-text = Text
font = Font
# The system's monospace font; $name is its name.
font-system = System ({ $name })
# Text size in points.
size = Size
# Space between the text and the edge of the pane.
padding = Room around it
cursor = Cursor
# Cursor shape.
cursor-block = Block
# Cursor shape: a thin vertical line.
cursor-beam = Beam
# Cursor shape.
cursor-underline = Underline
# Card title: what a new tab runs.
section-starting = Starting
# Label of the field naming the program to run.
run = Run
# Placeholder in that field.
login-shell-hint = Your login shell
run-hint = Empty runs your login shell. New tabs and panes start in the folder you're in.
# Card title: earlier output kept.
section-scrollback = Scrollback
lines-kept = Lines kept
lines-hint = For tabs and panes opened from now on.
# Card title.
section-selecting = Selecting and the bell
# Checkbox.
copy-on-select = Copy text as soon as it's selected
# Checkbox. The bell is the terminal's beep.
flash-bell = Flash the pane on the bell
# Card title.
section-closing = Closing
# Checkbox.
confirm-close = Ask before closing while a program is running
# "shell" and "ssh" are programs.
confirm-close-hint = Only when something other than the shell is running (an editor, a build, ssh…).
# On the Burrow Bubble page. "Burrow" is your server. "Burrow" is a name: keep it as it is, capitalized.
cloud-why = Pair this computer with your Burrow to keep Terminal's settings the same on every computer.
# On the Burrow Bubble page: what syncing covers.
cloud-settings = Keeps Terminal's look, fonts and keys the same on every paired computer.
# Under the Keyboard page.
keys-plain-ctrl = Plain Ctrl+letters go to the programs in the terminal, so Terminal's own keys use Ctrl+Shift.
# On the About page, under the name.
about-line = A terminal with tabs and split panes, in the look of Rivetsoft's apps.
# "alacritty_terminal" and "Apache-2.0" are names: keep them.
about-emulation = Terminal emulation by alacritty_terminal (Apache-2.0).

## AI tools: the Preferences page, and each tool's title and first sentence

prefs-tools-about = What AI assistants can use, and when they ask
tool-list_sessions = List open terminals
tool-list_sessions-about = See the terminals open in Rivet Terminal, with each one's number, window, tab, folder and what is running in it.
tool-read_output = Read a terminal's output
tool-read_output-about = Read the last lines of a terminal, including what has scrolled out of view.
tool-run_command = Run a command in a new tab
tool-run_command-about = Open a new tab in Rivet Terminal and run a command there in the person's shell, where they can see it.
