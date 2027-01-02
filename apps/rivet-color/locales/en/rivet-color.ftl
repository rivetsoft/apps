### Rivet Color, the color picker (apps/rivet-color). A "swatch" is a square of one color; a "palette" a saved set of them. English is the source.

## The command line: rivet-color --help, and what it prints. Keep the commands, their options and COLOR as they are; the descriptions are lined up after them by the program.

# The first line of --help.
help-title = Rivet Color: pick colors from the screen and keep them in palettes
help-usage = Usage:
help-desktop-entry = Add Rivet Color to the app launcher (for this user)
help-help = This help
help-version = The version
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }
help-open = Open the window, on the color picked last
# Keep the color codes as they are.
help-open-color = Open the window on a color (#d53f8c, rgb(213, 63, 140)…)
# Two lines.
help-pick =
    Pick a color from the screen with no window: copy it,
    keep it in the history and print it
help-convert = Print a color in another format
help-shell-plugin = Rivet Shell's Color plugin (the shell starts it)
# The last lines of --help. Keep the program names (niri, hyprpicker, grim, slurp, GNOME, KDE) and "Copy as", the window's words for the format setting, as your translation of copy-as says it.
help-notes =
    Copies are written the way chosen in the window (Copy as), unless --format says otherwise.
    Picking uses niri's own picker on niri, hyprpicker where it's installed, grim and slurp on
    other compositors that let programs read the screen, and the desktop's picker on GNOME
    and KDE.

## Errors on the command line, after "rivet-color: ". Clauses in lower case. $error is the system's reason.

error-no-program = couldn't find this program: { $error }
# $path is a file.
error-write = couldn't write { $path }: { $error }
# $option is what was typed.
error-unknown-option = unknown option { $option } (see --help)
error-window = couldn't open the window: { $error }
error-settings = couldn't save the settings: { $error }
# Keep the format names as they are.
error-format = --format takes hex, rgb, hsl or oklch
# $text is what was typed, in quotes. Keep the color codes as they are.
error-not-color = { $text } isn't a color (try #d53f8c, rgb(213, 63, 140) or hsl(329, 64%, 54%))
# $option is what was typed, in quotes.
error-unknown-option-or-color = unknown option or color { $option } (see --help)
# After picking with no window, when the color couldn't be copied. Keep wl-clipboard.
error-copy = couldn't copy it (install wl-clipboard)

## Notices after picking with no window (rivet-color pick, often on a key), and in the panel. $code is the color in the format chosen, such as "#d53f8c".

# Also the status bar after copying in the window.
notice-copied = Copied { $code }
# When it couldn't be copied.
notice-picked = Picked { $code }
# Keep wl-clipboard.
notice-install-clipboard = Install wl-clipboard to copy it too.
notice-cant-pick = Couldn't pick a color

## Why a color couldn't be picked. Sentences; keep the program names.

# $program is a program's name, such as "slurp"; $error is the system's reason.
pick-cant-run = Couldn't run { $program }: { $error }.
pick-cant-read = Couldn't read the screen there.
pick-needs-tools = Picking needs hyprpicker, or grim and slurp, on this desktop. Install one to pick from the screen.
pick-unsupported = This desktop can't pick a color from the screen.

## The menus. Menu items are Title Case in English; use your language's convention.

menu-edit = Edit
menu-view = View
menu-help = Help
# The toolbar button that opens the menus when the menu bar is hidden (its tooltip, and for screen readers).
menu-button = Menu
# The first menu, with Pick from Screen, Copy and Quit.
menu-color = Color
# The right-click menu on a swatch: a submenu of the palettes.
menu-add-to-palette = Add to Palette
menu-remove-from-history = Remove from History
menu-remove-from-palette = Remove from Palette

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

# Also the toolbar's main button.
action-pick = Pick from Screen
# Copies the color in the format chosen.
action-copy = Copy
action-new_palette = New Palette
action-rename_palette = Rename Palette…
action-delete_palette = Delete Palette…
action-clear_history = Clear History…
action-about = About Rivet Color
# Cards on the Keyboard page, named after the menus.
group-color = Color
group-help = Help

## Keyboard page: keys that can't be changed.

# Ctrl+V shows the color whose code was pasted.
key-show-a-color-code-pasted-in = Show a color code pasted in
key-move-a-slider = Move a slider
key-stop-picking = Stop picking
# In the keys column.
keys-arrow-keys = Arrow keys

## The toolbar.

# The Pick from Screen button while a pick is under way.
toolbar-picking = Picking…
tip-pick = Click anywhere on the screen to take its color
# The field a color code is typed in, for screen readers.
field-code = Color code
# A button, a right-click menu item and the word shown on a hovered format row: copies the color.
copy = Copy
# Beside the format choice (Hex, RGB, HSL, OKLCH): the format copies are written in. Hidden when the window is narrow.
copy-as = Copy as

## The left side: the color being looked at.

# For screen readers. $code is the color, such as "#d53f8c".
current-color = Current color { $code }
# For screen readers, on a format's row. $format is HEX, RGB, HSL or OKLCH; $code the color in it.
copy-format = Copy { $format } { $code }
# Section headings. Short.
heading-contrast = Contrast
# The color as text on white.
contrast-on-white = On white
contrast-on-black = On black
# The WCAG grade AA for large text only; keep "AA".
grade-aa-large = AA large text
# Under every WCAG grade.
grade-too-faint = Too faint for text
# For screen readers. $name is On white or On black; $ratio like "4.5:1"; $grade like "AA".
contrast-row = Contrast { $name }: { $ratio }  { $grade }
heading-adjust = Adjust
# Sliders.
slider-hue = Hue
slider-saturation = Saturation
slider-lightness = Lightness
# A slider's value, for screen readers.
slider-degrees = { $n } degrees
slider-percent = { $n } percent

## The right side: what goes with the color, the palettes and the history.

# Section headings. Short.
heading-shades = Shades
# Colors that go together, by their places on the color wheel.
heading-harmonies = Harmonies
heading-palettes = Palettes
heading-history = History
# The harmonies' names, the usual color theory terms.
harmony-complementary = Complementary
harmony-analogous = Analogous
harmony-triadic = Triadic
harmony-split = Split complementary
harmony-square = Square
# A small button by the History heading.
history-clear = Clear History
history-empty = Colors you pick or copy show here.
# A choice in the palettes list: the colors the desktop uses.
palette-desktop = Desktop colors
# The palettes list with none to choose.
palette-none = No palettes
# The palettes list, for screen readers.
palette-choice = Palette
# "Add Color" is palette-add.
palette-empty = This palette is empty. Add Color puts the color on the left in it.
# "New Palette" is the button's words.
palettes-none-yet = No palettes yet. New Palette starts one with this color.
# Small buttons beside the palettes list.
palette-new = New Palette
tip-palette-new = Start a palette with this color
palette-delete = Delete
# Also the button in the Rename Palette question.
palette-rename = Rename
palette-add = Add Color
tip-palette-add = Add this color to the palette
# The name a new palette gets; its file is named after it too.
palette-default = Palette
# The name a new palette gets when "Palette" is taken. $n is 2, 3…
palette-numbered = Palette { $n }

## Questions.

clear-title = { $count ->
    [one] Clear the color in the history?
   *[other] Clear the { $count } colors in the history?
}
# $name is the palette's name.
delete-title = Delete the palette “{ $name }”?
delete-button = Delete Palette
delete-line = Its file is removed too.
rename-title = Rename Palette
# The name field's hint.
rename-hint = Palette name

## The status bar. $code is a color, such as "#d53f8c"; $palette a palette's name; $error the system's reason.

# While a pick is under way.
said-picking = Click a color anywhere on the screen. Escape stops.
said-already = { $code } is already in { $palette }
said-added = Added { $code } to { $palette }
said-cant-save = Couldn't save { $palette }: { $error }
said-cant-save-new = Couldn't save the palette: { $error }
said-cant-rename = Couldn't rename the palette: { $error }
# What is kept, when nothing just happened. $colors and $palettes are counts.
status-kept = { $colors ->
    [one] { $colors } color
   *[other] { $colors } colors
} in the history · { $palettes ->
    [one] { $palettes } palette
   *[other] { $palettes } palettes
}

## Preferences.

# The line under the Appearance page's title.
prefs-appearance-about = Colors, style and text size
# The line under the Keyboard page's title.
prefs-keyboard-about = Keys and what they do
# The About page's line under the name.
about-line = Pick colors from the screen and keep them in palettes

## Rivet Shell's Color plugin: the panel item, its menu and @color in the launcher.

# A menu item and a launcher entry.
shell-pick = Pick a Color
shell-open = Open Rivet Color
# A heading in the menu, and the launcher's note on a recent color.
shell-recent = Recent
shell-recent-empty = Colors you pick show here
# A launcher entry that copies what was typed. $format is HEX, RGB, HSL or OKLCH.
shell-copy-as = Copy as { $format }
# The panel item's tooltip. $code is the color.
shell-tooltip = Last picked: { $code }. Middle-click to pick.
shell-tooltip-none = Pick a color from the screen
# A notice.
shell-cant-copy = Couldn't copy { $code }
# Keep wl-clipboard.
shell-install-clipboard = Install wl-clipboard to copy from the panel.
# A notice when what was typed after @color isn't a color.
shell-not-color = That isn't a color
# Keep the color codes as they are.
shell-not-color-line = Type one like #d53f8c, rgb(213, 63, 140) or hsl(329, 64%, 54%).

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Serve its tools to AI assistants, on standard input and output
prefs-tools-about = What AI assistants can use, and when they ask
tool-convert = Convert a color
tool-convert-about = Write a color as hex, RGB, HSL and OKLCH.
tool-check_contrast = Check contrast
tool-check_contrast-about = Measure how well text in one color stands out on another, from 1 to 21, and whether it passes WCAG AA and AAA for normal and large text.
tool-list_shades = List a color's shades
tool-list_shades-about = See lighter tints and darker shades of a color, in even steps, lightest first.
tool-list_harmony = List matching colors
tool-list_harmony-about = See the colors that go with a color, as a complementary, analogous, triadic, split or square harmony, starting with the color itself.
tool-list_history = List picked colors
tool-list_history-about = See the colors picked and copied lately, latest first.
tool-list_palettes = List palettes
tool-list_palettes-about = See the saved palettes, with their colors and the colors' names.
tool-add_to_palette = Add a color to a palette
tool-add_to_palette-about = Save a color in a palette, with a name if one is given.
tool-pick_color = Start the screen color picker
tool-pick_color-about = Start the color picker, so the person can pick a color from their screen.
