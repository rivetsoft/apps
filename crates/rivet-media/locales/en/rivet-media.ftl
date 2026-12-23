### Words about previews (crates/rivet-media): the facts under a preview, the light box,
### pictures that won't open and camera details. Shown by Rivet Files, Long Shot, FTP and
### Riveting. English is the source.

## Facts under a preview

# A fact's name, shown beside its value in a preview. Keep these short.
fact-format = Format
fact-dimensions = Dimensions
fact-color = Color
fact-megapixels = Megapixels
fact-lines = Lines
fact-words = Words
fact-characters = Characters
fact-encoding = Encoding
fact-line-endings = Line endings
fact-title = Title
# Who wrote a document.
fact-author = Author
# How many pages a document has.
fact-pages = Pages
fact-artist = Artist
fact-album = Album
fact-duration = Duration
# A video's size in pixels.
fact-resolution = Resolution
fact-frame-rate = Frame rate
fact-sample-rate = Sample rate
fact-codec = Codec
# The value of Format for an SVG picture.
format-scalable = Scalable vector
# The value of Dimensions. $width and $height are numbers of pixels.
dimensions-pixels = { $width } × { $height } pixels
# The value of Megapixels. $n is a number such as 12.3; MP is short for megapixels.
megapixels = { $n } MP
# The value of Encoding when the text isn't ASCII or UTF-8.
encoding-other = Other (not UTF-8)
# Shown instead of a preview of a very big picture.
too-large = Too large to preview
# Shown instead of a video's preview. ffmpeg is a program's name.
needs-ffmpeg-video = Install ffmpeg to preview videos
# Shown instead of a music file's details.
needs-ffmpeg-details = Install ffmpeg to see details
# Shown instead of a PDF's preview when it needs a password.
document-locked = Locked with a password

## The light box

# Tooltip on the light box's close button. Esc is the key.
close-esc = Close (Esc)
# Tooltip on the button beside Open that lists other apps.
open-with-other = Open with another application…
# Tooltip on the Open button. $action is its label, such as "Open with Long Shot"; Return is the key.
open-return = { $action } (Return)
# Tooltip on the play button while a video plays.
pause = Pause
# Tooltip on the play button. The video plays without sound.
play-muted = Play (muted)
# Shown in the light box when a file can't be shown.
no-preview = No preview for this file
# Tooltips on the arrows at the sides.
previous-arrow = Previous (left arrow key)
next-arrow = Next (right arrow key)

## Pictures

# A picture's colors: "RGB with transparency, 8-bit". $colors is one of the color-* messages below; $bits a number.
color-depth = { $colors }, { $bits }-bit
color-gray = Grayscale
color-gray-alpha = Grayscale with transparency
color-rgb = RGB
color-rgb-alpha = RGB with transparency
# A picture's kind when its format isn't known.
format-picture = Picture
# The kind of an SVG picture.
format-svg = SVG drawing
# The kind of a camera's raw file, shown through the preview picture inside it.
format-raw = Camera raw (its preview)
# Errors opening a picture. $error is the system's reason, in English.
picture-too-big = This file is too big to open as a picture.
picture-gone = This picture isn't there any more.
picture-no-permission = You don't have permission to open this picture.
picture-unreadable = This picture couldn't be read ({ $error }).
picture-damaged = This picture is damaged or incomplete ({ $error }).
picture-unknown-kind = This kind of picture can't be opened.
# $format is a picture format, such as HEIC or AVIF. libheif, ImageMagick and ffmpeg are programs.
picture-needs-tools = Install libheif's tools, ImageMagick or ffmpeg to open { $format } pictures.
picture-kind-unreadable = This { $format } picture couldn't be read.
drawing-unreadable = This drawing couldn't be read ({ $error }).
drawing-too-big = This drawing is too big to show.
raw-no-picture = This raw file has no picture inside that can be shown.
raw-unreadable = The picture inside this raw file couldn't be read.
# Shown under a picture drawn smaller than it is.
picture-shrunk = Shown smaller than it is: it's bigger than the graphics card can show at once.
# Shown under a long animation. $count is how many frames are shown.
picture-frames-cut = Only the first { $count } frames are shown: the animation is too long to keep in memory.

## Camera details

# A camera detail's name, shown beside its value in Long Shot's side panel.
exif-camera = Camera
exif-lens = Lens
# When the photo was taken.
exif-taken = Taken
exif-exposure = Exposure
exif-aperture = Aperture
exif-iso = ISO
exif-focal-length = Focal length
# The focal length and the same lens on a 35 mm camera: "4.2 mm (26 mm full-frame)". $focal is "4.2 mm"; $mm a number.
exif-focal-full-frame = { $focal } ({ $mm } mm full-frame)
exif-flash = Flash
# The value of Flash.
exif-flash-fired = Fired
exif-flash-off = Didn't fire
exif-location = Location
exif-software = Software
exif-artist = Artist
exif-copyright = Copyright

## Playback through libmpv (Rivet Cinema): when it can't play, what to install and why.

# When libmpv, the library that plays video, is missing: what to install. Keep the package names and distributions as they are.
mpv-missing = Install mpv-libs (Fedora), libmpv2 (Debian, Ubuntu), libmpv1 (Ubuntu 22.04) or mpv (Arch) to play video and audio.
# Why, on a line under it. Keep RIVET_CINEMA_NO_MPV: it is a setting's name.
mpv-turned-off = RIVET_CINEMA_NO_MPV is set.
mpv-player-only = The mpv player is installed, but not libmpv, its library.
mpv-not-found = No libmpv was found on this computer.
# $name is the library's file; $error is the system's reason, in English.
mpv-wont-open = { $name } is installed but wouldn't open. { $error }
mpv-wont-start = libmpv is installed but mpv wouldn't start.
# $name is a function the library lacks.
mpv-too-old = This libmpv is too old for Rivet Cinema: it has no { $name }.
