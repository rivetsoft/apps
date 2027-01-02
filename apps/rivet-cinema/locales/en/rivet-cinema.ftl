### Rivet Cinema, the video and music player (apps/rivet-cinema). English is the source.

## The command line: rivet-cinema --help, and what it prints. Keep the command, its options and FILE, FOLDER, PLAYLIST as they are; the descriptions are lined up after them by the program.

# The first line of --help.
help-title = Rivet Cinema: play videos and music from files and folders
help-usage = Usage:
help-desktop-entry = Add Rivet Cinema to the app launcher (for this user)
help-help = This help
help-version = The version
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }
help-open-empty = Open with nothing playing: open files, or drop them in
# Two lines.
help-play =
    Play these (a folder plays everything in it). With
    Rivet Cinema already open, they are added to its queue
help-new-window = Play these in a window of their own
# The last lines of --help. Keep the package names and distributions as they are.
help-libmpv =
    Rivet Cinema plays through libmpv. Install mpv-libs (Fedora), libmpv2 (Debian, Ubuntu),
    libmpv1 (Ubuntu 22.04) or mpv (Arch) if it isn't there.

## Errors on the command line, after "rivet-cinema: ". Clauses in lower case. $error is the system's reason.

error-no-program = couldn't find this program: { $error }
# $path is a file.
error-write = couldn't write { $path }: { $error }
# $option is what was typed.
error-unknown-option = unknown option { $option } (see --help)
error-window = couldn't open the window: { $error }
error-settings = couldn't save the settings: { $error }
# When the desktop's media keys and panel controls can't be connected. After "rivet-cinema: ".
error-mpris = the desktop's player controls won't reach Rivet Cinema: { $error }

## The window title, and what the system is told while a video plays.

# $title is what is playing.
window-title = { $title } – Rivet Cinema
# Why the screen shouldn't sleep; the system may show it.
inhibit-reason = Playing a video

## The menus. Menu items are Title Case in English; use your language's convention.

menu-file = File
menu-edit = Edit
menu-view = View
menu-help = Help
# The toolbar button that opens the menus when the menu bar is hidden (its tooltip, and for screen readers).
menu-button = Menu
menu-playback = Playback
menu-play = Play
menu-pause = Pause
# A submenu of playback speeds.
menu-speed = Speed
# A submenu.
menu-repeat = Repeat
# A choice in Repeat.
repeat-off = Off
# A choice in Repeat: start the queue again at its end.
repeat-queue = The Queue
# A choice in Repeat: play the same file again.
repeat-one = This One
menu-shuffle = Shuffle
# A submenu of audio tracks, and a button under the video.
menu-audio = Audio
# A submenu of subtitle tracks, and a button under the video.
menu-subtitles = Subtitles
# A choice in Subtitles: none shown.
subs-off = Off
subs-add = Add Subtitle File…
# Shows the subtitles a tenth of a second earlier.
subs-earlier = Earlier
subs-later = Later
# A note in the menu. $delay is in seconds, with its sign: "+0.3".
subs-delay = Delay { $delay } s
# A note in the Audio menu.
audio-none = No audio

## Tracks: how a menu and Details name each one.

# A track with no name or language. $id is its number.
track-number = Track { $id }
# $title is the track's own name, $language its language.
track-titled = { $title } ({ $language })
# Forced subtitles show only foreign speech. $track is the track as named above.
track-forced = { $track }, forced
# A track's language.
lang-en = English
lang-fr = French
lang-de = German
lang-es = Spanish
lang-it = Italian
lang-pt = Portuguese
lang-nl = Dutch
lang-sv = Swedish
lang-pl = Polish
lang-ru = Russian
lang-ja = Japanese
lang-zh = Chinese
lang-ko = Korean
lang-ar = Arabic
lang-hi = Hindi

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-open = Open File…
action-open_folder = Open Folder…
# Shows the file's tracks, size and length.
action-details = Details
action-play_pause = Play or Pause
# The file before this one in the queue.
action-previous = Previous
action-next = Next
# Back to the start of the file.
action-start_over = Start Over
action-slower = Slower
action-faster = Faster
action-normal_speed = Normal Speed
action-volume_up = Volume Up
action-volume_down = Volume Down
action-mute = Mute
action-back_5 = Back 5 Seconds
action-forward_5 = Forward 5 Seconds
action-back_10 = Back 10 Seconds
action-forward_10 = Forward 10 Seconds
action-back_1 = Back 1 Second
action-forward_1 = Forward 1 Second
action-back_30 = Back 30 Seconds
action-forward_30 = Forward 30 Seconds
# One video frame back, while paused.
action-frame_back = A Frame Back
action-frame_forward = A Frame Forward
action-next_audio = Next Audio Track
action-next_subtitles = Next Subtitles
action-subtitles_earlier = Subtitles Earlier
action-subtitles_later = Subtitles Later
# Shows or hides the queue beside the video.
action-queue = Queue
# The video in a small window that stays over the others.
action-on_top = Keep on Top
# Shows or hides the menu bar.
action-menu_bar = Show Menu Bar
action-about = About Rivet Cinema

## Keyboard page: groups of Rivet Cinema's own, and keys that can't be changed.

group-playback = Playback
# Moving through a file.
group-seek = Seek
group-audio-and-subtitles = Audio and subtitles
# 0 goes to the start, 5 halfway, 9 near the end.
key-go-to-a-tenth-of-the-way = Go to a tenth of the way
# The keys for the row above.
keys-0-to-9 = 0 to 9
key-leave-full-screen-or-the-small-window = Leave full screen or the small window

## The controls under the video. Tooltips, and names for screen readers.

tip-play = Play
tip-pause = Pause
# The big round button. Space is the key.
tip-play-space = Play (Space)
tip-pause-space = Pause (Space)
tip-previous = Previous
tip-next = Next
tip-mute = Mute
tip-unmute = Unmute
tip-full-screen = Full Screen
tip-leave-full-screen = Leave Full Screen
tip-on-top = Keep on Top in a Small Window
tip-queue = Queue
tip-subtitles = Subtitles
tip-audio = Audio track
# The speed button.
tip-speed = Speed
# $keys are the keys that change it: "[ and ]".
tip-speed-keys = Speed ({ $keys })
# Two keys in a tooltip: "[ and ]".
keys-and = { $first } and { $second }
# The speed button, for screen readers. $speed is like "1.5×".
speed-name = Speed, { $speed }
# A playback speed: "1.5×". $speed is the number.
speed = { $speed }×
# The volume slider, for screen readers.
volume-name = Volume
# $percent is 0 to 100.
volume-tip = Volume { $percent }%
# The seek bar, for screen readers.
seek-name = Seek
# Over the seek bar: the time, then the chapter there.
seek-chapter = { $time }  ·  { $chapter }
# The repeat button's tooltip.
repeat-tip-off = Repeat: off
repeat-tip-queue = Repeat: the queue
repeat-tip-one = Repeat: this one
# The repeat button in the queue.
repeat-tip = Repeat
# The shuffle button's tooltip.
shuffle-on = Shuffle: on
shuffle-off = Shuffle: off
# What a screen reader says the play button's key is.
described-space = Space

## The video.

# The video, for screen readers, when nothing is named.
video-name = Video
# Over the video when the queue is done.
video-ended = Played to the end of the queue
video-no-opengl = This window can't show video: it has no OpenGL.
# The small window, for screen readers.
pip-name = Video in a small window
pip-described = Space pauses it. Escape goes back to the full window.
# While files are dragged over the window.
drop-title = Drop to play
drop-line = Folders and playlists join the queue.
# With nothing open.
empty-title = Nothing playing
empty-line = Open a video, music or a folder, or drop one here.
# A button.
empty-open = Open File…
# When libmpv is missing; why and what to install shows under it.
empty-no-mpv = Rivet Cinema needs libmpv to play anything

## The queue beside the video.

# The heading.
queue-title = Queue
# How many files are queued.
queue-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
# A small button.
queue-clear = Clear
queue-clear-tip = Empty the queue; what is playing stops
queue-empty-title = Nothing queued
queue-empty-line = Open files or a folder, or drop them here.
# For screen readers, on each file in the queue. Keep the key names.
queue-row-described = Enter plays it. Delete removes it. Alt with Up or Down moves it.

## Messages at the bottom for a few seconds. $error is why, from the player.

# $speed is like "1.5×".
said-speed = Speed { $speed }
# $track is the subtitle track now on, or Off.
said-subtitles = Subtitles: { $track }
# $track is the audio track now playing.
said-audio = Audio: { $track }
# In "Subtitles: Off".
said-track-off = Off
# $delay in seconds with its sign: "+0.3".
said-sub-delay = Subtitle delay { $delay } s
# After opening a folder or playlist with nothing playable.
said-nothing = Nothing to play there.
# $time is where it started, like "12:30". Home is the key.
said-resumed = Started from { $time }. Press Home to start over.
error-subtitles = Couldn't load those subtitles.
# $name is the file's name.
error-play = Couldn't play { $name }.

## The file picker.

# The picker's title.
picker-file = Open a Video or Music File
picker-folder = Open a Folder
picker-subtitles = Add a Subtitle File

## Details: a window of the file's tracks, size and length. Row names are narrow.

details-title = Details
details-file = File
details-length = Length
# The video's size in pixels.
details-picture = Picture
# An album cover inside a music file.
details-cover = Cover
details-video = Video
details-audio = Audio
details-subtitles = Subtitles
# $track is the track's name; $codec its format, such as "h264".
details-track-codec = { $track }, { $codec }
# A track loaded from a separate file, such as subtitles.
details-track-external = { $track }, from a file of its own
# Details from inside the file.
meta-title = Title
meta-artist = Artist
meta-album = Album
meta-date = Date
meta-genre = Genre

## Preferences.

# The line under the Appearance page's title.
prefs-appearance-about = Colors, style and text size
# The line under the Keyboard page's title.
prefs-keyboard-about = Keys and what they do
# A page in the sidebar.
prefs-playback = Playback
# A page in the sidebar.
prefs-tracks = Audio and subtitles
prefs-playback-about = Where files start, and how video is decoded
prefs-tracks-about = Which tracks play, and the subtitles' size
# A card's heading.
prefs-card-playback = Playback
# A checkbox.
prefs-resume = Start where you left off
prefs-resume-hint = For files over a minute long.
# A checkbox.
prefs-hardware = Decode video with the graphics card
prefs-hardware-hint = Turn this off if video shows blocks, green frames or nothing at all.
# A card's heading.
prefs-languages = Languages
# A text box of language codes.
prefs-audio-langs = Audio languages
prefs-sub-langs = Subtitle languages
prefs-langs-hint = Language codes, first choice first.
# A card's heading.
prefs-subtitles = Subtitles
# Beside a slider in percent.
prefs-sub-size = Subtitle size
# A card's heading.
prefs-window = Window
# A checkbox.
prefs-menubar = Show the menu bar
# Under the app's name on the About page.
about-line = Play videos and music.

## AI tools: the command, the Preferences page, and each tool's title and first sentence

help-mcp = Serve its tools to AI assistants, on standard input and output
prefs-tools-about = What AI assistants can use, and when they ask
tool-now_playing = See what is playing
tool-now_playing-about = Get the title, artist and file Rivet Cinema is playing, how far in it is and how long it is.
tool-list_queue = List the queue
tool-list_queue-about = See the files in Rivet Cinema's queue, in order, and which one is playing.
tool-play_files = Play files
tool-play_files-about = Play video or music files, folders or playlists in Rivet Cinema, or add them to the end of its queue.
tool-control_playback = Control playback
tool-control_playback-about = Play, pause, stop, skip or seek in Rivet Cinema while it's open.
