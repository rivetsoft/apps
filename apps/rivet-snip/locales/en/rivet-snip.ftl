### Rivet Snip, the screenshot markup app (apps/rivet-snip). A "mark" is an arrow, box, text and so on drawn on the picture. English is the source.

## The command line: rivet-snip --help, and what it prints. Keep the commands, their options, FILE and SECONDS as they are; the descriptions are lined up after them by the program.

# The first line of --help.
help-title = Rivet Snip: clip and mark up screenshots, and record the screen
help-usage = Usage:
help-desktop-entry = Add Rivet Snip to the app launcher (for this user)
help-help = This help
help-version = The version
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }
# Keep the picture kinds.
help-open-file = Open a picture (PNG, JPEG or WebP) to clip and mark up
help-stdin = Read the picture from standard input
# Two lines.
help-capture =
    Take a picture of the screen and open it, after a wait
    if asked for
help-clipboard = Open the picture on the clipboard
help-empty = Open with no picture: take one, open one or paste one
help-record = Choose what to record
help-record-now = Start recording the screen
# The options of the line above.
help-record-options = With sound, or as WebM
help-record-stop = Stop the recording and save it
# Keep FILE.
help-video = Open, copy or trim a recording
# A heading.
help-options = Options:
# Two lines. Keep FILE.
help-replace =
    Save writes over FILE. Without it, Save makes a new file
    beside FILE and the original is left as it was.
# The last lines of --help. Keep the commands and keys as they are.
help-compositor =
    For a compositor: run `rivet-snip FILE --replace` on the screenshot it saved, or pipe the PNG
    to `rivet-snip -`. In the window: Ctrl+C copies the picture, Ctrl+S saves it.

## Errors on the command line, after "rivet-snip: ". Clauses in lower case. $error is the system's reason.

error-no-program = couldn't find this program: { $error }
# $path is a file.
error-write = couldn't write { $path }: { $error }
# $option is what was typed.
error-unknown-option = unknown option { $option } (see --help)
error-window = couldn't open the window: { $error }
error-settings = couldn't save the settings: { $error }
error-delay = --delay takes a number of seconds, up to 60

## Why a picture couldn't be opened or taken. $path is a file; $error the reason. Lower-case parts are put after one of the sentences.

# A sentence.
cant-open-picture = Couldn't open the picture: { $error }.
cant-take-screenshot = Couldn't take a screenshot: { $error }.
cant-open-clipboard = Couldn't open the clipboard's picture: { $error }.
cant-read-file = Couldn't read { $path }: { $error }
cant-open-file = Couldn't open { $path }: { $error }
cant-save-file = Couldn't save { $path }: { $error }.
# $error is the image library's own words.
not-a-picture = it isn't a picture this can read ({ $error })
picture-empty = the picture is empty
cant-read-stdin = couldn't read the picture: { $error }
# Nothing arrived on standard input.
no-picture-came = no picture came in
screenshot-refused = the desktop didn't allow a screenshot
# Keep wl-paste and wl-clipboard.
clipboard-needs-wl-paste = reading the clipboard from the command line needs wl-paste (wl-clipboard)
clipboard-no-picture = there is no picture on the clipboard

## File names.

# The name a new screenshot is saved under, before ".png". $date is like "2026-12-22 14-05-09". No slashes.
file-screenshot = Screenshot from { $date }
# The name a marked-up copy is saved under, before ".png", beside the picture it came from. $name is that picture's name. No slashes.
file-marked = { $name } marked
# The name used when a picture has none.
file-picture = Picture

## Screen recording: its windows, its tray item and its errors.

# A menu item (keep the …).
action-record_screen = Record the Screen…
# Headings in the window that asks what to record.
record-what = Record
record-sound = Sound
# What to record.
record-screen = Screen
record-window = Window
# A part of the screen that is dragged.
record-region = Region
record-microphone = Microphone
# What the computer plays through its speakers.
record-computer-sound = Computer sound
record-format = Format
# Buttons.
record-start = Record
record-cancel = Cancel
record-stop = Stop Recording
record-close = Close
record-open = Open
record-copy-path = Copy Path
record-trim = Trim…
record-save-trimmed = Save Trimmed
record-trim-start = Start
record-trim-end = End
# Why Trim is grayed out. Keep ffmpeg.
record-trim-needs = Trimming needs ffmpeg.
record-trim-failed = Couldn't trim the recording: { $error }
record-saved = Recording saved
record-failed = Couldn't record the screen
record-copied-path = Path copied
# Over the screen while a region is chosen.
record-drag = Drag over the part to record. Press Esc to cancel.
# The tray item. $time is like "1:23".
record-tray-time = Recording { $time }
# The name a recording is saved under, before ".mp4". $date is like "2026-12-22 14-05-09". No slashes.
record-file = Screen recording from { $date }
# The name of a trimmed copy. $name is the recording's name. No slashes.
record-file-trimmed = { $name } trimmed
record-none-running = nothing is being recorded
record-already = a recording is already running
record-cant-listen = couldn't listen for Stop: { $error }
# $path is a folder or a file.
record-cant-write = couldn't write { $path }: { $error }
# $error is the recording program's own last line.
record-didnt-start = The recording didn't start: { $error }
record-nothing = Nothing was recorded. { $error }
record-no-frame = couldn't get a picture of the shared screen
# $path is the folder the picture and sound are left in.
record-sound-failed = Couldn't add the sound ({ $error }). The files are in { $path }.
record-no-sound = no sound arrived, so the recording has none
# Keep the program names.
record-missing-screen = Install GStreamer with its PipeWire plugin, or wf-recorder.
record-missing-encoder = Install a video encoder for GStreamer (gst-plugins-good and gst-plugins-ugly).
record-missing-portal = Screen sharing isn't available on this desktop. Install xdg-desktop-portal and the backend for your desktop.
record-missing-window = Recording a window needs GStreamer with its PipeWire plugin, or gpu-screen-recorder.
record-missing-region = Recording a region needs wf-recorder and slurp.
record-missing-sound = Recording sound needs ffmpeg.
record-missing-pipewire = Recording sound needs PipeWire's pw-record.

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = File
menu-edit = Edit
menu-view = View
menu-help = Help
# The toolbar button that opens the menus when the menu bar is hidden (its tooltip, and for screen readers).
menu-button = Menu

## Keyboard actions: menu items, Quick Actions, the Keyboard page and the tools' tooltips.

# Also the button with no picture yet.
action-take_screenshot = Take a Screenshot
action-open = Open…
# Copies the marked-up picture.
action-copy = Copy
action-save_as = Save As…
# A setting: the window closes once the picture is copied.
action-close_after_copying = Close After Copying
# A mark is an arrow, box, text and so on drawn on the picture.
action-remove_mark = Remove Mark
action-undo_crop = Undo Crop
action-zoom_fit = Zoom to Fit
action-actual_size = Actual Size
# The tools, on buttons with a drawing only: these show in their tooltips and the menus. Short.
action-tool_select = Select
action-tool_crop = Crop
action-tool_arrow = Arrow
action-tool_line = Line
# A rectangle.
action-tool_box = Box
action-tool_oval = Oval
action-tool_pen = Pen
action-tool_highlighter = Highlighter
action-tool_text = Text
# Places numbered steps: 1, 2, 3…
action-tool_number = Number
# Hides what's under it.
action-tool_blur = Blur
action-about = About Rivet Snip
# Cards on the Keyboard page, named after the menus.
group-tools = Tools
group-help = Help

## Keyboard page: keys that can't be changed. Keep the key names; translate the words in them ("drag", "scroll").

key-paste-a-picture = Paste a picture
key-clear-the-selection-or-stop-a-crop = Clear the selection, or stop a crop
key-keep-a-line-straight-or-a-shape-square = Keep a line straight, or a shape square
key-finish-the-text-start-a-new-line-in-it = Finish the text / start a new line in it
key-zoom = Zoom
key-move-around-a-zoomed-picture = Move around a zoomed picture
keys-shift-drag = Shift+drag
keys-ctrl-scroll = Ctrl+scroll
keys-scroll-or-middle-drag = Scroll, or middle-drag

## What each tool does, after its name in its tooltip.

tip-select = Move a mark.
# $keys is the key that removes a mark, such as "Delete".
tip-select-remove = Move a mark, or remove it with { $keys }.
tip-crop = Drag over the part to keep.
tip-blur = Drag over what shouldn't be read.
tip-text = Click, type, then press Enter.
tip-number = Each click places the next number.
# Arrow, Line, Box and Oval.
tip-shape = Hold Shift to keep it straight or square.
# A tool's tooltip: $tool is its name (with its key), $what what it does.
tip-tool = { $tool }. { $what }

## The toolbar and the bar at the bottom.

# Buttons with labels.
toolbar-save = Save
toolbar-copy = Copy
# The row of colors to draw with, for screen readers.
colors = Color
# The colors, in their tooltips.
color-red = Red
color-orange = Orange
color-yellow = Yellow
color-green = Green
color-blue = Blue
color-pink = Pink
color-white = White
color-black = Black
# The row of line thicknesses, for screen readers.
widths = Line thickness
# The thicknesses, in their tooltips.
width-thin = Thin
width-medium = Medium
width-thick = Thick
# Where the zoom shows when the picture fits the window. Short.
zoom-fit = Fit

## The picture.

# With no picture.
empty-title = No picture yet
empty-line = Take a screenshot, open a picture with Ctrl+O, or paste one with Ctrl+V.
# The picture being marked up, for screen readers.
canvas = Picture
# Over the window while a file is dragged over it.
drop-open = Drop to open
# Sample words drawn on the made-up picture in screenshots of the app.
sample-text = Press this one

## The status bar.

said-copied = Copied to the clipboard
# $path is where, such as "~/Pictures/Screenshots/shot.png".
said-saved = Saved as { $path }
# $width and $height are in pixels.
said-cropped = Cropped to { $width } × { $height }
said-drop-first = Copy or save the marks first, then drop the picture again.

## Questions and the file picker.

ask-close = Close without copying or saving?
ask-close-button = Close
ask-open = Open another picture without copying or saving this one?
ask-open-button = Open Another
ask-line = The marks you made will be lost.
ask-keep = Keep Editing
# The file picker's titles.
picker-save = Save Picture
picker-open = Open Picture
# A kind of file in the file picker.
filter-png = PNG pictures

## Preferences.

# The line under the Appearance page's title.
prefs-appearance-about = Colors, style and text size
# The line under the Keyboard page's title.
prefs-keyboard-about = Keys and what they do
# The About page's line under the name.
about-line = Clip and mark up screenshots, then copy or save them

## AI tools

help-mcp = Serve its tools to AI assistants, on standard input and output
prefs-tools-about = What AI assistants can use, and when they ask
tool-list_captures = List screenshots and recordings
tool-list_captures-about = The screenshots and screen recordings saved on this computer, the newest first.
tool-take_screenshot = Take a screenshot
tool-take_screenshot-about = Save a picture of the whole screen with the other screenshots.
tool-open_picture = Open a picture in Rivet Snip
tool-open_picture-about = Open a picture in Rivet Snip's window, for the person to crop and mark up.
tool-start_recording = Record the screen
tool-start_recording-about = Record the screen, or a window or region the person chooses, with sound if asked for.
tool-stop_recording = Stop recording the screen
tool-stop_recording-about = End the recording Rivet Snip is making and save it in Videos.
