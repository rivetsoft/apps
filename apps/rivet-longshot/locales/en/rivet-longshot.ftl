### Rivet Long Shot, the picture viewer (apps/rivet-longshot). English is the source.

## The command line: rivet-longshot --help, and what it prints. Keep the command, its options and PICTURE, FOLDER as they are; the descriptions are lined up after them by the program.

# The first line of --help.
help-title = Rivet Long Shot: look through the pictures in a folder
help-usage = Usage:
help-open-empty = Open with no picture: open one, or drop one in
help-open-picture = Open a picture, and step through the rest of its folder
help-open-folder = Open the first picture in a folder
# Two lines. Keep name, size, type and modified out of it: they are in the command beside it.
help-sort =
    Step through the folder in this order (Rivet Files
    passes the order it shows the folder in)
help-slideshow = Start a slideshow from this picture
help-desktop-entry = Add Rivet Long Shot to the app launcher (for this user)
help-help = This help
help-version = The version
# The keys at the end of --help. Keep the key names (Left, Right, Shift+R, F5, Delete) as they are.
help-keys =
    Keys: Left and Right step, + and - zoom, 0 fits, 1 shows 100%, R and Shift+R turn, H and V
    flip, F5 starts a slideshow, F11 fills the screen, I shows the details, Delete moves the
    picture to the trash.
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }

## Errors on the command line, after "rivet-longshot: ". Clauses in lower case.

# $error is the system's reason.
error-no-program = couldn't find this program: { $error }
# $path is a file; $error is the system's reason.
error-write = couldn't write { $path }: { $error }
# Keep --sort, name, size, type and modified as they are: they are what the option takes.
error-sort = --sort takes name, size, type or modified
# $option is what was typed.
error-unknown-option = unknown option { $option } (see --help)
error-window = couldn't open the window: { $error }
error-settings = couldn't save the settings: { $error }
# Only when taking screenshots for the website.
error-samples = couldn't make the sample pictures: { $error }

## The window title.

# $name is the picture's file name.
window-title = { $name } – Rivet Long Shot

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = File
menu-edit = Edit
menu-view = View
menu-help = Help
# The toolbar button that opens the menus when the menu bar is hidden (for screen readers and its tooltip).
menu-button = Menu
# A submenu of the apps that open this kind of picture.
menu-open-with = Open With
# Puts the picture on the clipboard.
menu-copy = Copy
# A submenu of how long each picture shows in a slideshow.
menu-slideshow-speed = Slideshow Speed
# A choice in Slideshow Speed. $seconds is 3, 5, 10 or 20.
menu-every-seconds = { $seconds ->
    [one] Every Second
   *[other] Every { $seconds } Seconds
}

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

# Opens a picture.
action-open = Open…
# Opens a folder's first picture.
action-open_folder = Open Folder…
# Saves the picture turned the way it shows now.
action-save = Save the Turned Picture
action-save_as = Save a Copy…
# Makes the picture the desktop's wallpaper (only with Rivet Shell).
action-set_wallpaper = Set as Wallpaper
# Turns the picture a quarter turn counterclockwise.
action-turn_left = Turn Left
# Turns the picture a quarter turn clockwise.
action-turn_right = Turn Right
# Mirrors the picture left to right.
action-flip_across = Flip Across
# Mirrors the picture top to bottom.
action-flip_down = Flip Top to Bottom
# The picture before this one in the folder.
action-previous = Previous
# The picture after this one in the folder.
action-next = Next
action-first = First Picture
action-last = Last Picture
# Zooms so the whole picture fits the window.
action-fit = Fit the Window
# Shows the picture at 100%, one pixel for each pixel.
action-actual_size = Actual Size
# Shows or hides the details beside the picture.
action-details = Details
# Shows or hides the row of the folder's pictures along the bottom.
action-strip = Strip of Pictures
action-slideshow = Slideshow
action-about = About Rivet Long Shot

## Keyboard page: keys that can't be changed.

key-copy-the-picture = Copy the picture
key-pause-the-slideshow = Pause the slideshow
key-leave-the-slideshow-or-full-screen = Leave the slideshow or full screen

## The toolbar: tooltips on its buttons.

tip-open = Open a picture
tip-previous = Previous
tip-next = Next
tip-details = Details
tip-slideshow = Slideshow
tip-turn-right = Turn right
tip-turn-left = Turn left
tip-zoom-in = Zoom in
tip-zoom-out = Zoom out
# The flip button: it mirrors the picture left to right.
tip-flip = Flip across
# $across is the key that flips across, such as "H".
tip-flip-key = Flip across ({ $across })
# $across is the key that flips left to right, $down the one that flips top to bottom ("H", "V").
tip-flip-keys = Flip across ({ $across }); { $down } flips top to bottom
# The zoom level button: a click switches between fitting the window and 100%.
tip-zoom = Fit the window or show at 100%
# $fit is the key that fits the window ("0"), $actual the one that shows 100% ("1").
tip-zoom-keys = Fit the window ({ $fit }) or show at 100% ({ $actual })
# $fit is the key that fits the window ("0").
tip-zoom-fit-key = Fit the window ({ $fit }) or show at 100%
# $actual is the key that shows 100% ("1").
tip-zoom-actual-key = Fit the window or show at 100% ({ $actual })

## The toolbar: the picture's place in its folder and the zoom level.

# After the picture's name: "3 of 12". $place is its place in the folder, $total how many pictures the folder has.
count = { $place } of { $total }
# The zoom button's label while the picture fits the window. About 6 characters.
zoom-fit = Fit
# The zoom button's label: the zoom level, such as "150%".
zoom-percent = { $percent }%
# What screen readers say for the zoom button. $level is "Fit" or "150%".
zoom-name = Zoom, { $level }

## Messages that show for a few seconds at the bottom. $name is a picture's file name; $error is the system's reason.

# After saving the picture turned.
said-saved-turned = Saved turned.
# Shown with an Undo button.
said-trashed = Moved “{ $name }” to the trash.
said-copy-saved = Saved a copy as “{ $name }”.
# After copying the picture to the clipboard.
said-copied = Copied “{ $name }”.
said-wallpaper = “{ $name }” is the wallpaper now.
error-copy-save = Couldn't save a copy as “{ $name }”: { $error }.
error-trash = “{ $name }” couldn't be moved to the trash ({ $error }).
# After Undo, when another file now has the picture's name.
error-restore-taken = “{ $name }” is still in the trash: another file has its name now.
# After Undo.
error-restore = “{ $name }” couldn't be put back ({ $error }).
error-wallpaper = Rivet Shell couldn't be reached to change the wallpaper.
error-read = The picture couldn't be read ({ $error }).
error-read-plain = The picture couldn't be read.
error-copy = The picture couldn't be copied.

## Saving a turned picture: why it didn't work.

error-read-again = The picture couldn't be read again ({ $error }).
# The camera details inside a JPEG say which way is up; in this file they can't be changed safely.
error-jpeg-layout = This JPEG's details are laid out in a way that can't be changed safely, so it was left as it was.
error-write-turned = The turned picture couldn't be written ({ $error }).
error-cant-turn-kind = This kind of picture can't be saved turned.
error-permission = You don't have permission to change this picture.
error-save-turned = The turned picture couldn't be saved ({ $error }).

## The file picker.

# The picker's title.
picker-open-folder = Open a Folder
# The picker's title.
picker-open-picture = Open a Picture
# A filter in the picker: every kind of picture.
picker-pictures = Pictures
# The picker's title.
picker-save-copy = Save a Copy
# A filter in the picker. $kind is a file extension in capitals, such as "JPG".
picker-kind-pictures = { $kind } pictures

## The picture.

# In place of a picture that couldn't be read; the reason shows under it.
picture-cant-show = “{ $name }” can't be shown
# Over the picture while a slideshow is paused.
picture-paused = Slideshow paused
# The window with no picture open.
empty-title = No picture open
empty-line = Open one, or drop one here, to look through its folder.
# A button.
empty-open = Open…
# While a file is dragged over the window.
drop-to-open = Drop to open
# A round arrow at the picture's left side, for screen readers.
arrow-previous = Previous picture
arrow-next = Next picture
# The arrow's tooltip. Left is the key.
arrow-previous-tip = Previous (Left)
# Right is the key.
arrow-next-tip = Next (Right)
# The row of the folder's pictures along the bottom, for screen readers.
strip-name = Pictures in this folder

## A bar over the picture while it's turned or flipped.

turn-view-only = Turned for viewing only: this kind of picture can't be saved turned.
turn-ask = Turned for viewing. Save it this way?
# A button.
turn-save = Save
# A button: puts the picture back the way it was.
turn-back = Turn Back

## "Save the turned picture?", asked before moving on from a turned picture.

ask-title = Save the turned picture?
# A button.
ask-save = Save Turned
# A button: moves on without saving.
ask-leave = Leave As It Was
# For a JPEG.
ask-note-only = Only the note saying which way is up changes, so no pixel is lost.
# $kind is the picture's kind in capitals, such as "PNG".
ask-rewrite = It's written again as a { $kind } with the same pixels.
# $kind is the picture's kind in capitals, such as "PNG".
ask-rewrite-camera = It's written again as a { $kind } with the same pixels. Its camera details aren't kept.

## The details beside the picture. Row names are narrow; keep them short.

# Under the file name. $kind is the kind of file ("JPEG image"); $size its size ("2.4 MB").
details-kind-size = { $kind } · { $size }
# A card's heading.
details-picture = Picture
# A card's heading: the camera's details.
details-camera = Camera
# The picture's size in pixels.
details-size = Size
# $width and $height are numbers.
details-pixels = { $width } × { $height } pixels
# The picture's format, such as "JPEG".
details-kind = Kind
# How its colors are stored, such as "RGB, 8 bits".
details-color = Color
# For an animation: how many frames it has.
details-frames = Frames
# $frames is how many frames; $seconds how long it plays, such as "2.5".
details-frames-value = { $frames }, { $seconds } seconds
details-file-size = File size
# When the file last changed.
details-changed = Changed
# $date is a date such as "Mar 5, 2026"; $time a time such as "2:05 PM".
details-changed-value = { $date }, { $time }
details-folder = Folder

## Preferences: the line under each page's title, and the About page.

prefs-appearance-about = Colors, style and text size
prefs-keyboard-about = Keys and what they do
# Under the app's name on the About page.
about-line = Look through the pictures in a folder

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Serve its tools to AI assistants, on standard input and output
prefs-tools-about = What AI assistants can use, and when they ask
tool-list_pictures = List a folder's pictures
tool-list_pictures-about = The pictures in a folder, in the order the viewer steps through them, each with its size and when it was changed.
tool-read_details = Read a picture's details
tool-read_details-about = A picture's size in pixels, format, colors, frames and what the camera wrote down: when, the camera, the lens, the exposure and the place.
tool-turn_picture = Turn or flip a picture
tool-turn_picture-about = Turn a picture a quarter turn, upside down, or flip it, and save it that way in its file.
tool-open_picture = Open a picture in Rivet Long Shot
tool-open_picture-about = Show a picture to the person in a Rivet Long Shot window, with the rest of its folder to step through.
