### Words every Rivet app shares (crates/rivet-look): Preferences, About, the Keyboard page,
### Quick Actions, dialogs, the file picker and small controls. English is the source.

## Preferences, the window every app has

# The Preferences window's title.
prefs-title = Preferences
# Placeholder in the search field over the list of pages.
prefs-search = Search preferences
# The search box's hint where "Search preferences" doesn't fit.
prefs-search-short = Search
# Shown in the sidebar when the search finds no page.
prefs-no-pages = No pages match
# A page in Preferences' sidebar: the keyboard shortcuts.
prefs-page-keyboard = Keyboard
# The last page in Preferences: the app's name, version and source.
prefs-page-about = About
# A page in Preferences: style, colors and text size.
prefs-page-appearance = Appearance
# A page in Preferences: the app's everyday settings.
prefs-page-general = General
# A page in Preferences: which tools AI assistants may use in this app.
prefs-page-ai-tools = AI Tools

## The Appearance page

# Card title: the look (Modern, Retro, Glass).
appearance-style = Style
# Card title.
appearance-desktop-colors = Desktop colors
# Checkbox: take colors from the desktop's theme (for example the wallpaper's).
appearance-follow-desktop-colors = Follow desktop colors
# Card title.
appearance-colors = Colors
# Label beside the choice of Follow System, Light or Dark.
appearance-light-or-dark = Light or dark
# One of three buttons in a row; keep it short.
appearance-follow-system = Follow System
# Button: the light look.
appearance-light = Light
# Button: the dark look.
appearance-dark = Dark
# Label beside a row of color dots: the highlight color.
appearance-accent = Accent
# Label beside the text size buttons.
appearance-text-size = Text size
# One of four buttons in a row: the desktop's own text size.
appearance-text-like-desktop = Like the Desktop
# Text size button.
appearance-text-small = Small
# Text size button.
appearance-text-medium = Medium
# Text size button.
appearance-text-large = Large
# Under the color choices while they're turned off. "Follow desktop colors" is the checkbox above (appearance-follow-desktop-colors); use the same words.
appearance-desktop-in-charge = Your desktop colors are in charge. Turn off Follow desktop colors to choose here.
# Small line beside the desktop's colors, saying where they come from. Starts lowercase because it follows other words. "Rivet Shell" is a product name: keep it.
palette-from-shell = the colors chosen in Rivet Shell's settings
# The same, when the colors come from a theme file. $file is its name, such as colors.css.
palette-from-file = from { $file }
# Shown after setting up matugen (a program that makes colors from the wallpaper) when it was set up already. "matugen" is a program's name, always lowercase: keep it. "Rivet" is the product: keep it.
palette-matugen-refreshed = The Rivet template was refreshed; matugen already knows about it.
# Shown after setting up matugen for the first time. "matugen" is a program's name, always lowercase: keep it. "Rivet" is the product: keep it.
palette-matugen-added = Added a Rivet template to matugen. The next time matugen runs, Rivet will recolor itself.
# The name of one of Rivet's three looks: clean and flat. Rivet's site and docs use this name too: pick one translation and keep it everywhere, or keep the English name.
style-modern = Modern
# The name of a look: outlined stickers and hard shadows, like old print. Rivet's site and docs use this name too: pick one translation and keep it everywhere, or keep the English name.
style-retro = Retro
# The name of a look: see-through, blurred surfaces. Rivet's site and docs use this name too: pick one translation and keep it everywhere, or keep the English name.
style-glass = Glass
# The name of a look: warm beige, bevelled buttons and gradient title bars, an homage to late-1990s desktops (in its dark version, charcoal with a gloss). Rivet's site and docs use this name too: pick one translation and keep it everywhere, or keep the English name.
style-beige = Aged Beige
# How strongly Retro uses color: gently. A playful pair with strength-loud: keep the contrast between quiet and loud, not a technical word.
strength-calm = Calm
# How strongly Retro uses color: boldly. A playful pair with strength-calm: keep the contrast between quiet and loud, not a technical word.
strength-loud = Loud
# Button beside Modern, Retro and Glass: use the desktop's look.
style-follow-desktop = Follow the Desktop
# Small line under the style buttons.
style-chosen-in-shell = The desktop's style is chosen on the Appearance page of Rivet Shell's settings.
# Small line under Glass's sliders.
style-glass-everywhere = These apply to Rivetsoft's apps drawn in Glass.
# Switch label on the Appearance page: buttons light up under the mouse pointer.
style-glow = Glowing buttons
# Small line under it. Delete and Remove are button names: use the app's own words for them.
style-glow-about = Main buttons glow in your accent when you point at them, and Delete and Remove glow red.
# Slider label: how see-through Glass is.
glass-clarity = Clarity
# Slider label: how much what's behind is blurred.
glass-blur = Blur
# Label: what color the glass takes.
glass-tint = Tint
# Slider label: how strong the bright line along the glass's edge is.
glass-edge = Edge
# Tint button: gray.
glass-tint-neutral = Neutral
# Tint button: the accent color.
glass-tint-accent = Accent
# Tint button: the wallpaper's colors.
glass-tint-wallpaper = Wallpaper
# Switch: lists and text fields are see-through too, not only bars and panels.
glass-see-through = See-through lists and fields
# Switch: a soft highlight on panels.
glass-sheen = Sheen
# Under the Sheen switch.
glass-sheen-about = A soft light down from the top of panels and pop-ups.
# Switch, for people who find see-through surfaces hard to read.
glass-reduce = Reduce transparency
# Under that switch.
glass-reduce-about = Surfaces stay nearly solid, keeping their edge and tint.
# Shown when the compositor can't blur behind windows. Softcore, Hyprland, niri and KWin are program names: don't translate them, and keep the versions. "Glass" is the style's name (style-glass): use the same word.
glass-no-blur = Glass stays mostly solid here: blur behind windows needs Softcore, Hyprland, niri 26.04 or KWin 6.7, or later.
# Accent color names, shown as tooltips on color dots.
accent-blue = Blue
accent-green = Green
accent-teal = Teal
accent-purple = Purple
accent-pink = Pink
accent-yellow = Yellow
accent-orange = Orange
accent-red = Red
accent-gray = Gray

## About and AI Tools

# Under the app's name on the About page. $version is like 0.6.1.
about-version = Version { $version }
# Under the version on the About page: who the app is from.
about-publisher = From Rivetsoft
# A link to the app's code on GitHub.
about-source = Source code
# Card title on the AI Tools page.
tools-access = Access
# Switch. $app is the app's name, such as Rivet Files.
tools-let-use = Let AI tools use { $app }
# Under that switch. "Assistants" are AI apps the person connects.
tools-let-use-about = Assistants you connect can use the tools below, with the window open or closed.
# Switch.
tools-ask = Ask before a change
# Under that switch.
tools-ask-about = Your AI app asks you before a tool changes anything or reads something private.
# Card title: the list of tools.
tools-tools = Tools
# A small tag beside a tool that only reads. Keep it to one or two words.
tools-reads = Reads
# Tag beside a tool that changes things, when asking first is on.
tools-asks-first = Asks first
# Tag beside a tool that changes things.
tools-changes = Changes
# Tag beside a tool that deletes things: it always asks.
tools-always-asks = Always asks
# Under the tools while they're off. Repeats the switch's words (tools-let-use).
tools-off-hint = Turn on Let AI tools use { $app } to choose tools.
# Card title on the AI Tools page: connecting an AI app to this app's tools.
tools-connect = Connect an AI app
# Row label. MCP is the name AI apps use for tool connections; keep "MCP" as it is.
tools-copy = Copy MCP setup
# Under that label: what to do with what was copied.
tools-copy-about = Paste it into your AI app's MCP settings.
# Button: copy the setup for this app alone.
tools-copy-this = This App
# Button: copy the setup that reaches the tools of each Rivetsoft app that has them.
tools-copy-all = Rivetsoft's Apps
# Shown under the label for a moment after a button copied the setup.
tools-copied = Copied.

## Dialogs and windows

# Button that closes a question and changes nothing.
dialog-cancel = Cancel
# Button beside a destructive action (Delete): keep things as they are.
dialog-keep = Keep It
# Button that closes a sheet of facts.
dialog-close = Close
# Tooltip on a window button: show the window again after it was rolled up to its title bar.
window-unroll = Unroll
# Tooltip: shrink the window to its title bar.
window-roll-up = Roll up
# Tooltip: back to its size before it was maximized.
window-restore = Restore
# Tooltip.
window-maximize = Maximize
# Tooltip on a window's close button.
window-close = Close
# Title after the app crashed and was started again. $app is its name.
crash-closed = { $app } closed unexpectedly
# Title after the app hit an error it survived. $app is its name.
crash-problem = { $app } ran into a problem
# First line after a crash. "Nothing has been sent" is a promise: keep it plain and certain.
crash-saved = A report was saved on this computer. Nothing has been sent anywhere.
crash-look-over = Names, file paths and addresses are left out, but look it over before you share it.
# Shown when the report didn't fit in the link that opens a GitHub issue.
crash-too-long = The report was too long for the link, so it's copied. Paste it into the issue.
# Button label for a moment after copying.
crash-copied = Copied
# Button.
crash-copy = Copy Report
# Button: open the folder the report is in.
crash-open-folder = Open Folder
# Button: open a new GitHub issue.
crash-report = Report on GitHub
# Tooltip on that button.
crash-report-tip = Opens a new issue with this report filled in, for you to check and send

## The file picker Rivet shows when the desktop has none

# Button.
chooser-open = Open
# Button.
chooser-choose-folder = Choose Folder
# Button: save over a file of the same name.
chooser-replace = Replace
# Button.
chooser-save = Save
chooser-own = The desktop's file picker isn't available, so Rivet's own is shown.
# Button: go to the folder this one is in. One short word.
chooser-up = Up
chooser-up-tip = The folder this one is in
# Name of the field holding the folder's path, read by screen readers.
chooser-folder = Folder
chooser-reading = Reading the folder…
chooser-empty = Nothing here to choose. Go up, or type a folder above.
# Label of the field for the new file's name.
chooser-name = Name
# Name of the list of file types to show, read by screen readers.
chooser-show = Show
# $path is a folder path.
chooser-no-folder = There's no folder at { $path }.
chooser-pick-file = Choose a file first.
chooser-type-name = Type a name for the file first.
# $name is the file's name. "Replace" is the button (chooser-replace).
chooser-exists = { $name } is already here. Choose Replace to save over it.
# $path is a folder; $error is the system's reason, which stays in English.
chooser-cant-read = Couldn't read { $path }: { $error }.

## The Keyboard page and Quick Actions (Ctrl+Shift+P)

# Placeholder in the search field.
keys-search = Search keys
keys-none-match = No keys match
# Button: every key back to how it came.
keys-reset-all = Reset All
# Question before resetting.
keys-reset-all-title = Reset all keys?
keys-reset-all-line = Every key you changed goes back to how it was.
# Shown in a row waiting for the person to press keys. Keep it short.
keys-press = Press the new keys
# Shown in a row whose action has no keys.
keys-no-key = No key
# Right-click menu item: give the action more keys, keeping its own.
keys-add = Add Keys
# Menu item.
keys-remove = Remove Keys
# Button: this action's keys back to how they came.
keys-reset = Reset
# Small button on a row.
keys-change = Change
# $action is the other action's name, such as Find.
keys-used-by = Already used by { $action }.
# Small button: take the keys from the other action.
keys-replace = Replace
keys-taken-by-desktop = Your desktop uses these keys.
# Ctrl, Alt and Shift are key names: keep them in English, as the Keyboard page writes keys.
keys-needs-ctrl-or-alt = Add Ctrl or Alt, so typing never sets it off.
keys-needs-shift = Add Shift: programs in the terminal use Ctrl and a letter.
# Softcore is the name of Rivet's compositor; don't translate it.
keys-taken-by-softcore = Softcore uses these keys.
# A tooltip with its keys after it: "Back (Alt+Left)".
keys-tip = { $tip } ({ $keys })
# Placeholder in the Quick Actions panel's search field.
quick-actions-hint = Type a command or option…
quick-actions-none = No matching commands
# In the panel's key legend: Up/Down choose. One lowercase word.
quick-choose = choose
# In the legend: Enter runs the command.
quick-run = run
# In the legend: Esc closes the panel.
quick-close = close

## Keyboard page groups, the cards actions are on

# Group of actions that move around.
group-go = Go
group-window = Window
group-view = View
group-edit = Edit
group-file = File
group-tabs = Tabs
# Panes are the parts a window is split into.
group-panes = Panes

## Standard actions: menu items and the Keyboard page's rows. Menu items in Title Case in English; use your language's convention.

# Opens a panel to find a file or place by typing.
action-quick_open = Quick Open
# Opens a panel to find a command by typing.
action-quick_actions = Quick Actions
action-preferences = Preferences
action-keyboard_shortcuts = Keyboard Shortcuts
# Shows or hides the menu bar.
action-menu_bar = Menu Bar
# Shows or hides the sidebar.
action-sidebar = Sidebar
action-full_screen = Full Screen
# A mode with everything but the content hidden.
action-zen = Zen Mode
action-zoom_in = Zoom In
action-zoom_out = Zoom Out
# Back to the size before zooming (100%). Use your language's usual menu words for this, such as "Actual Size" or "Reset Zoom".
action-zoom_reset = Usual Size
action-reload = Reload
action-find = Find
action-find_next = Find Next
action-find_previous = Find Previous
action-replace = Replace
action-undo = Undo
action-redo = Redo
action-select_all = Select All
action-rename = Rename
action-trash = Move to Trash
# Deletes without the trash.
action-delete = Delete Permanently
action-properties = Properties
action-new_window = New Window
action-new_folder = New Folder
action-open = Open
action-open_folder = Open Folder
action-save = Save
action-save_as = Save As
action-save_all = Save All
action-close_window = Close Window
action-quit = Quit
action-new_tab = New Tab
action-close_tab = Close Tab
action-reopen_tab = Reopen Closed Tab
action-next_tab = Next Tab
action-previous_tab = Previous Tab
action-move_tab_right = Move Tab Right
action-move_tab_left = Move Tab Left
# Splits the window, adding a pane.
action-new_pane = New Pane
action-next_pane = Next Pane
action-previous_pane = Previous Pane
action-close_pane = Close Pane
action-move_pane_forward = Move Pane Forward
action-move_pane_back = Move Pane Back
# Go back to the previous place, as in a browser.
action-back = Back
action-forward = Forward
# Go to the folder this one is in.
action-up = Open Parent

## Small shared controls

# Tooltip on an arrow button that moves an item up a list.
move-up = Move up
move-down = Move down
# Tooltip on an × button that takes an item out of a list.
remove = Remove
# Read by screen readers on a spinner.
loading = Loading
# Said by a screen reader when a choice in a row of choices is picked from the keyboard, as in "150%, selected".
picked = { $choice }, selected
# Placeholder in the font picker's search field.
font-hint = Type a font name…
font-none = No matching font
# Tooltip in the toolbar editor.
toolbar-remove = Remove from the toolbar
# Button: the toolbar back to how it came.
toolbar-reset = Reset to Default
# Tooltip on an address that isn't valid. $address is what was typed.
people-not-email = { $address } isn't an email address
# Read by screen readers: the row of tabs.
tabs = Tabs
# Read by screen readers on a tab with unsaved changes.
tabs-unsaved = Changes not saved
# Tooltip on an arrow when there are more tabs than fit.
tabs-scroll-left = Scroll the tabs left
tabs-scroll-right = Scroll the tabs right
# How panes are arranged: one big pane on the left, the rest stacked on the right.
layout-tall = Tall
# One big pane on top, the rest side by side under it: a wide layout. Translate the shape (wide, broad), never a word about bodies.
layout-fat = Fat
layout-grid = Grid
layout-side-by-side = Side by Side
# One above another.
layout-stacked = Stacked
# Only one pane shows at a time.
layout-one = One at a Time
# Tooltip on the × in a search field.
search-clear = Clear the search
# Button on a message in the status bar.
status-dismiss = Dismiss
# Button on a message saying something was done: take it back.
status-undo = Undo
# Read by screen readers on a tree row's arrow.
list-collapse = Collapse
list-expand = Expand
# The right-click menu on text.
clip-cut = Cut
# Menu item, and a button that copies a path or command.
clip-copy = Copy
# That button's label for a moment after copying.
clip-copied = Copied
clip-paste = Paste
clip-select-all = Select All

# Title bars (rivet-look's decor): the choices for a bar's buttons, title, height and unfocused look.
decor-left = Left
decor-right = Right
decor-center = Center
decor-look-boxes = Boxes
decor-look-circles = Circles
decor-look-pill = Pill
decor-look-lights = Traffic lights
decor-look-glyphs = Symbols only
decor-look-bevels = Bevels
decor-compact = Compact
decor-normal = Normal
decor-tall = Tall
decor-unfocused-dim = Dimmed
decor-unfocused-hide = Buttons hidden
decor-unfocused-same = Same as focused
decor-float = Float
decor-tile = Back in a column
window-minimize = Minimize
