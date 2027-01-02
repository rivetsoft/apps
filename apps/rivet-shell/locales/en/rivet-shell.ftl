### Rivet Shell's words: its panels, pop-ups, launcher, lock screen and Settings. English is the source.

## What screen readers say

access-launcher = Launcher
access-calendar = Calendar
access-power = Power
access-quick-settings = Quick settings
access-widgets = Widgets
access-arrange-widgets = Arrange widgets
access-dock-menu = Dock menu
access-downloads = Downloads
access-trash = Trash
access-wi-fi = Wi-Fi
access-ai-usage = AI usage
access-weather = Weather
access-notifications = Notifications
access-sound = Sound
access-battery = Battery
access-plugin-menu = Plugin menu
access-tray-menu = Tray menu
access-menu = Menu
access-about-this-computer = About This Computer
access-now-playing = Now playing
access-authentication = Authentication
access-clipboard-history = Clipboard history

## The AI Usage pop-up

ai-pop-ai-usage = AI Usage
ai-pop-claude-code-no-sessions-running = Claude Code: no sessions running
ai-pop-claude-code-isnt-installed = Claude Code isn't installed
ai-pop-claude-running = Claude Code: { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } running
ai-pop-claude-busy = Claude Code: { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } running · working now
ai-pop-refresh-now = Refresh now
ai-pop-no-providers-turned-on-choose-them-in-settings-p = No providers turned on. Choose them in Settings › Panels.
ai-pop-none-of-the-providers-turned-on-is-set-up-on-thi = None of the providers turned on is set up on this computer.
ai-pop-pin-to-the-panel = Pin to the panel
ai-pop-take-off-the-panel = Take off the panel
ai-pop-no-sessions-in-the-last-7-days = No sessions in the last 7 days.
ai-pop-no-limits-to-show = No limits to show.
ai-pop-reading = Reading…
# Under a limit's bar, when it resets: "Resets in 3 days". $when is "in 3 days", "in 2 h 5 min" or "now".
ai-pop-resets = Resets { $when }
# A limit's figure: "45% used", "55% left".
ai-pop-percent-used = { $percent }% used
ai-pop-percent-left = { $percent }% left

## The App Menu item and the Rivet menu

appmenu-no-menu-for-that-window = no menu for that window
appmenu-create-new-folder = Create New Folder
appmenu-create-new-document = Create New Document
appmenu-new-window = New Window
appmenu-new-tab = New Tab
appmenu-open-in-terminal = Open in Terminal
appmenu-properties = Properties
appmenu-close-tab = Close Tab
appmenu-close-window = Close Window
appmenu-undo-rename = Undo Rename
appmenu-redo = Redo
appmenu-cut = Cut
appmenu-copy = Copy
appmenu-paste = Paste
appmenu-select-all = Select All
appmenu-copy-location = Copy Location
appmenu-rename = Rename…
appmenu-move-to-trash = Move to Trash
appmenu-delete-permanently = Delete Permanently
appmenu-preferences = Preferences
appmenu-reload = Reload
appmenu-icons = Icons
appmenu-list = List
appmenu-compact = Compact
appmenu-columns = Columns
appmenu-show-hidden-files = Show Hidden Files
appmenu-picture-thumbnails = Picture Thumbnails
appmenu-sidebar = Sidebar
appmenu-peek = Peek
appmenu-statusbar = Statusbar
appmenu-split-view = Split View
appmenu-quick-open = Quick Open
appmenu-quick-actions = Quick Actions
appmenu-back = Back
appmenu-forward = Forward
appmenu-open-parent = Open Parent
appmenu-home = Home
appmenu-file-system = File System
appmenu-recent = Recent
appmenu-trash = Trash
appmenu-location = Location…
appmenu-search-for-files = Search for Files…
appmenu-add-to-bookmarks = Add to Bookmarks
appmenu-documents = Documents
appmenu-projects = Projects
appmenu-photos = Photos
appmenu-keyboard-shortcuts = Keyboard Shortcuts
appmenu-about-rivet = About Rivet
appmenu-file = File
appmenu-edit = Edit
appmenu-view = View
appmenu-go = Go
appmenu-bookmarks = Bookmarks
appmenu-help = Help

## About This Computer

appmenu-ui-about-this-computer = About This Computer
appmenu-ui-settings = Settings…
appmenu-ui-lock = Lock
appmenu-ui-suspend = Suspend
appmenu-ui-log-out = Log Out…
appmenu-ui-restart = Restart…
appmenu-ui-shut-down = Shut Down…
appmenu-ui-no-menu = No menu
appmenu-ui-back = Back
appmenu-ui-computer = Computer
appmenu-ui-processor = Processor
appmenu-ui-memory = Memory
appmenu-ui-desktop = Desktop
appmenu-ui-kernel = Kernel
appmenu-ui-up = Up
appmenu-ui-force-quit = Force Quit { $name }
appmenu-ui-desktop-on = Rivet Shell { $version } on { $compositor }
appmenu-ui-up-minutes = { $minutes ->
        [one] 1 minute
       *[other] { $minutes } minutes
    }
appmenu-ui-up-hours = { $hours ->
        [one] 1 hour
       *[other] { $hours } hours
    }, { $minutes ->
        [one] 1 minute
       *[other] { $minutes } minutes
    }
appmenu-ui-up-days = { $days ->
        [one] 1 day
       *[other] { $days } days
    }, { $hours ->
        [one] 1 hour
       *[other] { $hours } hours
    }
appmenu-ui-threads = { $threads } threads
appmenu-ui-model-threads = { $model }, { $threads } threads
# Memory in gigabytes: "16 GB".
appmenu-ui-gb = { $size } GB

## Sound devices

audio-over-the-network = Over the network
audio-couldnt-read-the-sound-devices-is-pactl-installe = Couldn't read the sound devices (is pactl installed?)
audio-an-app = An app
audio-speaker = Speaker
audio-built-in-audio = Built-in Audio
audio-living-room-tv = Living Room TV
audio-digital-microphone = Digital Microphone
audio-headset-microphone = Headset Microphone

## Passwords

auth-the-lock-screen-cant-check-passwords-on-this-sys = The lock screen can't check passwords on this system yet.
auth-the-lock-screen-cant-find-this-systems-password = The lock screen can't find this system's password check.
auth-this-systems-password-check-lets-wrong-passwords = This system's password check lets wrong passwords through.

## The password window for administrator rights

auth-pop-enter-your-password = Enter your password
auth-pop-enter-users-password = Enter { $user }'s password
auth-pop-password = Password
auth-pop-allow = Allow
auth-pop-cancel = Cancel
auth-couldnt-check-the-password-try-again = Couldn't check the password. Try again.

## The keyring's password window (Rivet Lockbox)

# Title. { $collection } is the keyring's name, such as Login.
keyring-unlock-collection = Unlock { $collection }
# Title, for a new keyring.
keyring-choose-a-password-for-collection = Choose a password for { $collection }
keyring-change-the-password-for-collection = Change the password for { $collection }
# { $app } is the name of the app asking.
keyring-app-wants-to-use-your-saved-passwords = { $app } wants to use your saved passwords.
keyring-an-app-wants-to-use-your-saved-passwords = An app wants to use your saved passwords.
keyring-use-your-login-password-to-unlock-it-when-you-log-in = Use your login password and it unlocks when you log in.
keyring-apps-keep-their-saved-passwords = Your saved passwords stay as they are.
keyring-password = Password
keyring-new-password = New password
keyring-new-password-again = New password again
keyring-wrong-password-try-again = That password wasn't right. Try again.
keyring-the-passwords-didnt-match = The passwords didn't match. Try again.
keyring-unlock = Unlock
keyring-next = Next
keyring-create = Create
keyring-change = Change

## The panel

bar-more-items = More items
bar-muted = Muted
bar-next = Next
bar-previous = Previous
bar-playing = Playing
bar-right-click-for-the-next-player = Right-click for the next player
bar-show-fewer = Show fewer
bar-show-the-rest = Show the rest
bar-right-click-to-let-it-roll-up-by-itself = Right-click to let it roll up by itself.
bar-right-click-to-keep-it-open = Right-click to keep it open.
bar-more-menus = More menus
bar-apps = Apps
bar-processor-use-memory-in-use = Processor use · memory in use
bar-click-to-open = Click to open { $app }
bar-weather = Weather
bar-wi-fi = Wi-Fi
bar-wi-fi-network = Wi-Fi: { $name }
bar-wired = Wired
bar-not-connected = Not connected
bar-ai-usage = AI usage
bar-ai-left-tip = Left · click for details
bar-ai-used-tip = Used · click for details
bar-bluetooth-on-click-for-devices = Bluetooth on · click for devices
bar-bluetooth-off-click-for-devices = Bluetooth off · click for devices
bar-do-not-disturb = Do Not Disturb
bar-no-notifications = No notifications
bar-clipboard-history = Clipboard history
bar-floating-windows = Floating windows
bar-windows-in-rows = Windows in rows
bar-windows-in-columns = Windows in columns
bar-quick-settings = Quick settings
bar-lock-suspend-restart-shut-down = Lock, suspend, restart, shut down
bar-claude-running = Claude Code: { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } running
bar-claude-busy = Claude Code: { $count ->
        [one] 1 session
       *[other] { $count } sessions
    } running, working
bar-workspace = Workspace { $name }
bar-workspace-on = Workspace { $name } ({ $compositor })
bar-workspace-named-on = Workspace { $name } · { $label } ({ $compositor })
bar-scroll-to-switch = { $name } · scroll to switch
bar-weather-tip =
    { $place }
    { $temp }, { $sky }{ $today }
    Click for the forecast
bar-volume-tip-scroll = { $now } · click for sound devices · middle-click to { $click } · scroll to change
bar-volume-tip = { $now } · click for sound devices · middle-click to { $click }
bar-network-tip = { $tip } · click for networks
bar-battery-tip = { $tip } · click for battery and power mode
bar-softcore-tip =
    { $tip }
    Layout, title bars, gaps and display
bar-user-tip =
    { $user }
    Lock, log out, restart, shut down
bar-high-low = high { $high } low { $low }
bar-volume-percent = Volume { $percent }%
# What a middle click does: it's put into bar-volume-tip as "middle-click to …".
bar-unmute = unmute
bar-mute = mute
bar-brightness = Brightness { $percent }%
bar-brightness-scroll = Brightness { $percent }% · scroll to change
bar-notifications-count = { $count ->
        [one] 1 notification
       *[other] { $count } notifications
    }
bar-plugin-stopped = { $name } stopped
bar-battery = Battery { $percent }%
bar-battery-charging = Battery { $percent }%, charging
bar-battery-state = Battery { $percent }%, { $state }
bar-rivet-menu = Rivet menu
# The processor's load and the memory in use: "12%  ·  6.3 GB".
bar-cpu-memory = { $cpu }%  ·  { $memory } GB

## The battery pop-up

battery-pop-charging = Charging
battery-pop-on-battery = On battery
battery-pop-fully-charged = Fully charged
battery-pop-plugged-in-not-charging = Plugged in, not charging
battery-pop-power-saver = Power Saver
battery-pop-performance = Performance
battery-pop-balanced = Balanced
battery-pop-battery = Battery
battery-pop-no-battery = No battery
battery-pop-battery-health = Battery health
battery-pop-power-mode = Power Mode
battery-pop-devices = Devices
battery-pop-full-in = Full in { $time }
battery-pop-time-left = { $time } left
battery-pop-percent-charging = { $percent }%, charging
# The way to Settings' Idle & Lock page.
battery-pop-idle-lock-settings = Idle & Lock settings

## Widgets on the desktop and the HUD

board-system = System
board-open-app = Open { $app }
board-processor = Processor
board-memory = Memory
board-battery = Battery
board-up-for = Up for
board-coming-up = Coming Up
board-nothing-coming-up = Nothing coming up
board-turn-on-a-calendar-plugin-to-see-events-here = Turn on a calendar plugin to see events here
board-today = Today
board-tomorrow = Tomorrow
board-all-day = All day
board-search-apps = Search apps…
board-no-app-has-that-in-its-name = No app has that in its name.
board-choose-a-place-in-settings = Choose a place in Settings
board-nothing-is-playing = Nothing is playing
board-now-playing = Now Playing
board-widget = Widget
board-resize-widget = Resize widget
board-on-every-display = On Every Display
board-remove = Remove
board-its-own-size = Its Own Size
board-editing-the-hud = Editing the HUD
board-editing-the-desktops-widgets = Editing the desktop's widgets
board-done = Done
board-lock-to-grid = Lock to Grid
board-desktop = Desktop
board-memory-of = { $used } of { $total } GB
board-percent-charging = { $percent }%, charging
board-only-on = Only on { $display }
board-add = Add { $widget }
board-edit = Edit
# How long the computer has been up: "3 d 4 h", "4 h 12 min".
board-uptime-days = { $days } d { $hours } h
board-uptime-hours = { $hours } h { $minutes } min

## Browser colors

browser-pkexec-isnt-installed = pkexec isn't installed
browser-the-password-wasnt-given = the password wasn't given
browser-it-didnt-work = it didn't work

## Quick settings sliders

cc-notification = Notification
cc-dismiss = Dismiss
cc-remove = Remove
cc-hide = Hide
cc-caps-lock = Caps Lock
cc-num-lock = Num Lock
cc-on = On
cc-off = Off
cc-muted = Muted

## The clipboard

clip-the-panels-items-can-be-dragged-between-zones-an = The panel's items can be dragged between zones, and each zone keeps its own order when the panel moves to another edge.

## The clipboard pop-up

clip-pop-clipboard = Clipboard
clip-pop-nothing-copied-yet = Nothing copied yet
clip-pop-1-copy = 1 copy
clip-pop-clear-all = Clear All
clip-pop-pinned-copies-stay = Pinned copies stay
clip-pop-pinned-when = Pinned · { $when }
clip-pop-text-and-pictures-you-copy-appear-here = Text and pictures you copy appear here
clip-pop-pinned = Pinned
clip-pop-unpin = Unpin
clip-pop-pin = Pin
clip-pop-remove = Remove
clip-pop-edit-image = Edit Image
clip-pop-put-back-on-the-clipboard = Put back on the clipboard
clip-picture-size = Picture, { $width } × { $height }
clip-pop-copies = { $count } copies
clip-pop-copies-pinned = { $count } copies · { $pinned } pinned

## Settings' choices

config-top = Top
config-bottom = Bottom
config-left = Left
config-right = Right
config-none = None
config-fade = Fade
config-wipe = Wipe
config-slide = Slide
config-spring = Spring
config-spring-soft = Soft
config-spring-medium = Medium
config-spring-bouncy = Bouncy
config-unfold = Unfold
config-soft-focus = Soft focus
config-grow = Grow
config-menu = Menu
config-dialog = Dialog
config-row = Row
config-pills = Pills
config-dots = Dots
config-numbers = Numbers
config-squares = Squares
config-sliders = Sliders
config-switches = Switches
config-tiles = Tiles
config-gear = Gear
config-grid = Grid
config-system = System
config-custom = Custom
config-their-colors = Their Colors
config-like-the-panel = Like the Panel
config-highlight = Highlight
config-title-artist = Title · Artist
config-artist-title = Artist · Title
config-title = Title
config-no-text = No Text
config-volume = Volume
config-seek = Seek
config-track = Track
config-nothing = Nothing
config-icon-percent = Icon & Percent
config-icon = Icon
config-percent = Percent
config-clock = Clock
config-weather = Weather
config-now-playing = Now Playing
config-calendar = Calendar
config-events = Events
config-apps = Apps

## Network and Bluetooth pop-ups

conn-turn-off = Turn off
conn-turn-on = Turn on
conn-open-settings = Open settings
conn-wi-fi-isnt-available = Wi-Fi isn't available
conn-wired-wi-fi-off = Wired · Wi-Fi off
conn-off = Off
conn-wired = Wired
conn-not-connected = Not connected
conn-wi-fi = Wi-Fi
conn-look-for-networks-again = Look for networks again
conn-connected = Connected
conn-network-settings = Network Settings…
conn-turn-wi-fi-on-to-see-networks = Turn Wi-Fi on to see networks
conn-no-networks-found = No networks found
conn-looking-for-networks = Looking for networks…
conn-connecting = Connecting…
conn-saved = Saved
conn-secured = Secured
conn-open = Open
conn-disconnect = Disconnect
conn-forget = Forget
conn-password = Password
conn-join = Join
conn-no-bluetooth-adapter = No Bluetooth adapter
conn-looking-for-devices = Looking for devices…
conn-a-device = a device
conn-on = On
conn-look-for-devices = Look for devices
conn-turn-bluetooth-on-to-see-devices = Turn Bluetooth on to see devices
conn-my-devices = My Devices
conn-none-paired-yet = None paired yet
conn-other-devices = Other Devices
conn-looking = Looking…
conn-none-found-make-the-device-discoverable-then-loo = None found · make the device discoverable, then look again
conn-bluetooth-settings = Bluetooth Settings…
conn-disconnecting = Disconnecting…
conn-pairing = Pairing…
conn-click-to-pair = Click to pair
conn-connected-to = Connected to { $name }
conn-devices-connected = { $count ->
        [one] 1 device connected
       *[other] { $count } devices connected
    }

## Screens

displays-niris-outputs-couldnt-be-read = niri's outputs couldn't be read
displays-niris-outputs-couldnt-be-read-why = niri's outputs couldn't be read: { $why }
displays-hyprlands-monitors-couldnt-be-read = Hyprland's monitors couldn't be read
displays-cant-be-read-from = Displays can't be read from { $compositor }.
displays-hyprlands-monitors-couldnt-be-read-why = Hyprland's monitors couldn't be read: { $why }
comp-couldnt-keep-a-copy = couldn't keep a copy as { $file }: { $e }

## Restarts

guard-a-panic = a panic

## Idle

## The launcher

launcher-search-apps-type-a-sum-or-for-commands = Search apps, type a sum, or @ for commands…
launcher-search-apps-or-type-a-sum = Search apps, or type a sum…
launcher-search-apps-or-for-commands = Search apps, or @ for commands…
launcher-search-apps = Search apps…
launcher-search-apps-and-files-type-a-sum-or-for-commands = Search apps and files, type a sum, or @ for commands…
launcher-search-apps-and-files-or-type-a-sum = Search apps and files, or type a sum…
launcher-search-apps-and-files-or-for-commands = Search apps and files, or @ for commands…
launcher-search-apps-and-files = Search apps and files…
launcher-search-in = Search { $name }…
launcher-enter-to-copy = Enter to copy
launcher-favorites-go-here-right-click-an-app-below-to-ad = Favorites go here: right-click an app below to add it.
launcher-favorite = Favorite
launcher-enter = Enter
launcher-text-and-pictures-you-copy-appear-here = Text and pictures you copy appear here
launcher-no-matches = No matches
launcher-no-commands-yet-plugins-add-them = No commands yet: plugins add them
launcher-no-command-by-that-name = No command by that name
launcher-no-apps-match = No apps match
launcher-favorites = Favorites
launcher-all-apps = All apps
launcher-open = Open
launcher-remove = Remove
launcher-arrows = Arrows
launcher-move = Move
launcher-add-to-favorites = Add to favorites
launcher-remove-from-favorites = Remove from favorites
launcher-remove-from-favorites-ctrl-d = Remove from favorites (Ctrl+D)
launcher-add-to-favorites-ctrl-d = Add to favorites (Ctrl+D)
launcher-remove-from-favorites-2 = Remove from Favorites
launcher-add-to-favorites-2 = Add to Favorites
launcher-unpin-from-dock = Unpin from Dock
launcher-pin-to-dock = Pin to Dock
launcher-hide-from-launcher = Hide from Launcher
launcher-pinned-when = Pinned · { $when }
launcher-ctrl-d-or-right-click = Ctrl+D or right-click
launcher-clipboard-history = Clipboard History
# A plugin's row with what was typed after its keyword: Search “rivets”.
launcher-plugin-row-words = { $label } “{ $words }”
launcher-files = Files
launcher-show-in-files = Show in Files
launcher-ctrl-enter = Ctrl+Enter

## The lock screen

lock-cant-lock-the-screen = Can't lock the screen

## Messages

## The media player pop-up

media-pop-nothing-is-playing = Nothing is playing
media-pop-music-and-videos-from-any-app-show-here = Music and videos from any app show here.
media-pop-playing = Playing
media-pop-shuffle-on = Shuffle: on
media-pop-shuffle-off = Shuffle: off
media-pop-previous = Previous
media-pop-next = Next
media-pop-pause = Pause
media-pop-play = Play
media-pop-position = Position
media-pop-player-volume = Player volume
media-pop-open-app = Open { $app }
media-pop-show-player = Show { $player }
# What a screen reader says of the position: "1:05 of 3:40".
media-pop-position-of = { $at } of { $length }

## Media players

mpris-repeat-off = Repeat: off
mpris-repeat-all = Repeat: all
mpris-repeat-this-track = Repeat: this track

## Notifications

notes-edit-image-2 = Edit Image
notes-another-notification-service-is-running-mako-dun = another notification service is running (mako, dunst or another shell), so Rivet Shell leaves notifications to it

## The notifications pop-up

notes-pop-other = Other
notes-pop-notifications = Notifications
notes-pop-do-not-disturb-is-on-new-ones-wait-here = Do Not Disturb is on · new ones wait here
notes-pop-nothing-new = Nothing new
notes-pop-1-notification = 1 notification
notes-pop-clear-all = Clear All
notes-pop-clear-app = Clear { $app }
notes-pop-turn-off-do-not-disturb = Turn off Do Not Disturb
notes-pop-do-not-disturb-is-on-notifications-skip-the-card = Do Not Disturb is on: notifications skip the cards and wait here
notes-pop-youre-all-caught-up = You're all caught up
notes-pop-clear = Clear
notes-pop-remove = Remove
notes-pop-notifications-n = { $count } notifications

## Panels

panels-spacer = Spacer
panels-start = Start
panels-center = Center
panels-end = End
panels-top = Top
panels-middle = Middle
panels-bottom = Bottom
panels-compact = Compact
panels-normal = Normal
panels-large = Large
panels-sub-panel = Sub Panel
panels-left = Left
panels-right = Right
panels-bar = Bar
panels-line = Line
panels-arrow = Arrow
panels-dots = Dots
# An item whose plugin isn't installed: its id.
panels-plugin-id = { $id } (plugin)
panels-unknown-id = { $id } (unknown)

## Places and the trash

places-pop-downloads = Downloads
places-pop-nothing-downloaded-yet = Nothing downloaded yet
places-pop-this-account-has-no-downloads-folder = This account has no Downloads folder
places-pop-open-downloads = Open Downloads
places-pop-empty-the-trash = Empty the Trash?
places-pop-keep-them = Keep Them
places-pop-empty-trash = Empty Trash
places-pop-trash-is-empty = Trash is empty
places-pop-trash-1-item = Trash · 1 item
places-pop-trash-items = Trash · { $count ->
        [one] 1 item
       *[other] { $count } items
    }
places-pop-open = Open
places-pop-empty-trash-2 = Empty Trash…
places-pop-items-deleted-for-good = { $count ->
        [one] The 1 item in it is deleted for good.
       *[other] The { $count } items in it are deleted for good.
    }
places-pop-now = now
places-pop-minutes-short = { $minutes } min
places-pop-hours-short = { $hours } h
# A download's day, when it's older than a week: "5 Mar".
places-pop-day-month = { $day } { $month }

## Installing plugins

plugin-store-the-plugin-didnt-install = the plugin didn't install
plugin-store-its-plugin-conf-doesnt-say-which-program-to-run = Its plugin.conf doesn't say which program to run, so it can't be installed.
plugin-store-weather = Weather
plugin-store-todays-forecast-on-the-panel-and-the-week-in-its = Today's forecast on the panel, and the week in its menu.
plugin-store-pomodoro = Pomodoro
plugin-store-a-work-timer-on-the-panel-that-tells-you-when-to = A work timer on the panel that tells you when to take a break.
plugin-store-already-here = { $name } is already here under that name ({ $folder }), so this one would never run.
# The plugin that comes with the shell: its name and description in Settings › Plugins.
plugin-disk-name = Disk Space
plugin-disk-description = Free space on your disk; click for every disk, and open one

## Plugins

## Administrator rights

polkit-couldnt-tell-which-login-session-this-is = couldn't tell which login session this is
polkit-that-password-wasnt-right-try-again = That password wasn't right. Try again.
polkit-couldnt-check-the-password-try-again = Couldn't check the password. Try again.
polkit-polkits-helper-program-isnt-installed = polkit's helper program isn't installed
polkit-no-way-to-answer-the-helper = no way to answer the helper
polkit-no-way-to-hear-the-helper = no way to hear the helper
polkit-authentication-is-required-to-install-software = Authentication is required to install software
polkit-password = Password

## The power menu

power-ui-click-again = Click again
power-ui-click-again-to = { $action }? Click again
power-ui-power = Power
power-ui-lock = Lock
power-ui-suspend = Suspend
power-ui-log-out = Log Out
power-ui-restart = Restart
power-ui-shut-down = Shut Down
power-ui-up-hours = Up { $hours } h { $minutes } min
# One line under each action's name in the power dialog, saying what it does.
power-ui-lock-hint = Your apps stay open behind your password.
power-ui-suspend-hint = The computer sleeps until you wake it.
power-ui-log-out-hint = Closes your apps and signs you out.
power-ui-restart-hint = Closes your apps and starts the computer again.
power-ui-shut-down-hint = Closes your apps and turns the computer off.

## The power dialog

# The line over the list of actions in Aged Beige's light dialog, in the words of a 1990s shut-down dialog.
power-dialog-question = What do you want the computer to do?
# The heading of Aged Beige's dark dialog, in the words of an early-2000s one.
power-dialog-turn-off = Turn Off Computer
# The countdown before the computer shuts down. $seconds is the whole seconds left, 30 to 0.
power-dialog-shutting-down-in =
    { $seconds ->
        [one] Shutting down in { $seconds } second
       *[other] Shutting down in { $seconds } seconds
    }
# The countdown before the computer restarts. $seconds is the whole seconds left, 30 to 0.
power-dialog-restarting-in =
    { $seconds ->
        [one] Restarting in { $seconds } second
       *[other] Restarting in { $seconds } seconds
    }
# Under the countdown, and under Log Out when it asks first.
power-dialog-unsaved = Unsaved work in open apps may be lost.
# Button: stops the countdown and closes the dialog.
power-dialog-cancel = Cancel
# Button: shuts down without waiting for the countdown.
power-dialog-shut-down-now = Shut Down Now
# Button: restarts without waiting for the countdown.
power-dialog-restart-now = Restart Now
# The key that picks each action in the power dialog, shown on a small key beside it: one
# letter, different for each of the five, that a keyboard in this language can type.
power-dialog-key-lock = L
power-dialog-key-suspend = S
power-dialog-key-log-out = O
power-dialog-key-restart = R
power-dialog-key-shut-down = U

## Setups (Import / Export): a saved setup was called a profile, and its ids still are

profile-this-isnt-a-rivet-shell-profile = This isn't a Rivet Shell setup file.
profile-this-profile-is-from-a-newer-rivet-shell-update = This setup is from a newer Rivet Shell. Update Rivet Shell to use it.
profile-this-profiles-settings-are-too-long = This setup's settings are too long.
profile-this-file-is-too-big-to-be-a-rivet-shell-profile = This file is too big to be a Rivet Shell setup.
profile-couldnt-open-the-file = Couldn't open the file: { $why }
profile-couldnt-save = Couldn't save the setup: { $why }
profile-couldnt-save-pictures = Couldn't save the setup's pictures: { $why }
profile-couldnt-keep-a-copy = Couldn't keep a copy of your setup now, so nothing changed: { $why }
profile-this-computer = This computer

## Quick settings

quick-off = Off
quick-on-wired-in-use = On · wired in use
quick-on = On
quick-wi-fi = Wi-Fi
quick-night-light = Night Light
quick-night-light-other = { $program } is running
quick-night-light-cant = Not on this screen
quick-do-not-disturb = Do Not Disturb
quick-keep-awake = Keep Awake
quick-screen-stays-on = Screen stays on
quick-power-saver = Power saver
quick-performance = Performance
quick-balanced = Balanced
quick-power-mode = Power Mode
quick-microphone = Microphone
quick-muted = Muted
quick-floating-windows = Floating Windows
quick-on-for-this-workspace = On for this workspace
quick-dark-style = Dark Style
quick-sound-and-display = Sound and Display
quick-toggles = Toggles
quick-now-playing = Now Playing
quick-volume = Volume
quick-brightness = Brightness
quick-level = Level
quick-lock-suspend-restart-shut-down = Lock, suspend, restart, shut down
quick-settings = Settings
quick-unmute = Unmute
quick-mute = Mute
quick-networks = Networks
quick-devices = Devices
quick-vpn-settings = VPN settings
quick-playing = Playing
quick-previous = Previous
quick-pause = Pause
quick-play = Play
quick-next = Next
quick-up-days = Up { $days } d { $hours } h
quick-up-hours = Up { $hours } h { $minutes } min
quick-back = Back
quick-outputs = Sound outputs
quick-command-hint = Type a setting: wifi off, vol 30, dark
quick-command-turn-on = Turn on { $what }
quick-command-turn-off = Turn off { $what }
quick-command-volume = Set the volume to { $level }%
quick-command-brightness = Set the brightness to { $level }%
quick-command-nothing = Nothing matches “{ $query }”

## Wi-Fi and Bluetooth radios

radio-it-didnt-work = it didn't work
radio-wrong-password = Couldn't join { $name }: wrong password?
radio-couldnt-join = Couldn't join { $name }: { $why }
radio-couldnt-connect = Couldn't connect: { $why }
# An error under the list of Bluetooth devices. { $why } is one of the bt- reasons below, or BlueZ's own words.
radio-couldnt-pair = Couldn't pair: { $why }
# A reason, after "Couldn't pair: ". The page adds the period.
bt-pairing-was-turned-down = the pairing was turned down
bt-the-code-didnt-match = the code didn't match
bt-the-device-didnt-answer = the device didn't answer
bt-the-device-is-no-longer-in-range = the device is no longer in range
# An error after sending a file over Bluetooth. { $why } is the Bluetooth service's own words. The page adds the period.
bt-the-device-didnt-take-the-file = The device didn't take the file: { $why }
bt-the-file-wasnt-sent = The file wasn't sent
# A headset's sound profile in a list: for listening. The codec's name may follow in parentheses.
bt-sound-music = Music
# A headset's sound profile in a list: its microphone works, and the sound is poorer.
bt-sound-calls = Calls, with its microphone
bt-sound-le-audio = LE Audio
bt-sound-off = Off
# { $why } is NetworkManager's own words. The page adds the period.
net-couldnt-start-the-hotspot = Couldn't start the hotspot: { $why }
# A hint under the VPN list. networkmanager-openvpn is a package's name: keep it as it is.
net-install-networkmanager-openvpn-to-import-ovpn-files = Install networkmanager-openvpn to import OpenVPN files.
# Shown above Apply when IPv4 or IPv6 is set to Manual and the Address field is empty.
net-manual-needs-an-address = Type an address to use Manual.
net-that-address-doesnt-look-right = An address looks like 192.168.1.24/24 or fd00::24/64.
net-that-gateway-doesnt-look-right = The gateway is one address, like 192.168.1.1.
net-that-dns-server-doesnt-look-right = DNS servers are addresses with commas between, like 1.1.1.1, 9.9.9.9.
# An error. The page adds the period.
net-this-connection-isnt-saved = This connection isn't saved on this computer
# An error after Share. The page adds the period.
net-this-network-cant-be-shared-as-a-code = The network's password couldn't be read, so there is no code to show
# An error after choosing a file that isn't a VPN file. The page adds the period.
net-vpn-files-end-in-conf-or-ovpn = Choose a WireGuard .conf or OpenVPN .ovpn file

## Sample words in screenshots

shot-wireless-mouse = Wireless Mouse
shot-headphones = Headphones
shot-last-7-days = Last 7 days
shot-sessions = Sessions
shot-messages = Messages
shot-tool-calls = Tool calls
shot-tokens = Tokens
shot-active = Active
shot-cost = Cost
shot-home = Home
shot-home-5g = Home 5G
shot-corner-caf = Corner Café
shot-neighbours = Neighbors
shot-library-guest = Library Guest
shot-wired-connection-1 = Wired connection 1
shot-keyboard = Keyboard
shot-speaker-in-the-kitchen = Speaker in the Kitchen
shot-lighthouse-keeping-explained = Lighthouse keeping, explained
shot-copy-finished = Copy finished
shot-42-files-copied-to-backups = 42 files copied to Backups
shot-open-folder = Open Folder
shot-calendar = Calendar
shot-team-check-in-in-10-minutes = Team check-in in 10 minutes
shot-updates = Updates
shot-updates-are-ready = Updates are ready
shot-restart-when-it-suits-you-to-finish-installing-t = Restart when it suits you to finish installing them.
shot-screenshot-saved = Screenshot saved
shot-shortcuts = Shortcuts
shot-couldnt-reach-the-weather-service = Couldn't reach the weather service.
shot-standup = Standup
shot-lunch-with-sam = Lunch with Sam
shot-design-review = Design review
shot-gym = Gym
shot-release-planning = Release planning
shot-bins-out = Bins out
shot-dentist = Dentist
shot-trip-to-the-coast = Trip to the coast
shot-mums-birthday = Mum's birthday
shot-open-the-start-page = Open the Start Page
shot-groups = Groups
shot-daily = Daily
shot-mail = Mail
shot-news = News
shot-work = Work
shot-tickets = Tickets
shot-docs = Docs
shot-staging = Staging
shot-analytics = Analytics
shot-projects = Projects
shot-crates = Crates
shot-bookmarks = Bookmarks
shot-bookmarks-9-links = Bookmarks: 9 links
shot-notes = Notes
shot-3-open-todos = 3 open todos
shot-reply-to-sam = Reply to Sam
shot-today = Today
shot-ship-the-shell = Ship the shell
shot-new-note = New Note
shot-2-connections = 2 connections
shot-photos = Photos
shot-edit = Edit
shot-3-recent-folders = 3 recent folders
shot-disk-space = Disk Space
shot-212-gb-free-of-476-gb = 212 GB free of 476 GB
shot-410-mb-free-of-1-gb = 410 MB free of 1 GB

## Softcore

softcore-no-settings-in-the-description = no settings in the description

## Softcore's workspaces

softcore-live-columns = Columns
softcore-live-rows = Rows
softcore-live-floating = Floating
softcore-live-no-display-has-the-focus = No display has the focus.
softcore-live-the-focused-display-wasnt-found = The focused display wasn't found.

## The Softcore pop-up

softcore-pop-gaps-between-windows = Gaps between windows
softcore-pop-display = Display
softcore-pop-set-this-display-up-on-the-displays-page-first = Set this display up on the Displays page first.
softcore-pop-scale = Scale
softcore-pop-smaller = Smaller
softcore-pop-larger = Larger
softcore-pop-resolution = Resolution
softcore-pop-higher = Higher
softcore-pop-lower = Lower
softcore-pop-refresh-rate = Refresh rate
softcore-pop-faster = Faster
softcore-pop-slower = Slower
softcore-pop-go-back = Go Back
softcore-pop-keep = Keep
softcore-pop-reading = Reading…
softcore-pop-layout-of-this-workspace = Layout of this workspace
softcore-pop-back-to-the-displays-layout = Back to the display's layout
softcore-pop-back-to-px = Back to { $px } px
softcore-pop-title-bars = Title bars
softcore-pop-display-settings = Display Settings…
softcore-pop-displays = Displays
softcore-pop-off = Off
softcore-pop-floating-windows = Floating Windows
softcore-pop-all-windows = All Windows
softcore-pop-goes-back-in = Goes back in { $seconds } s
softcore-pop-workspace-on = Workspace { $name } on { $display }
softcore-pop-workspace = Workspace { $name }
softcore-pop-softcore-settings = Softcore Settings…
softcore-program-couldnt-be-run = Softcore's program couldn't be run ({ $e })

## The sound pop-up

sound-pop-volume = Volume
sound-pop-mute = Mute
sound-pop-mute-the-microphone = Mute the microphone
sound-pop-unmute = Unmute
sound-pop-muted = Muted
sound-pop-in-use = In use
sound-pop-use-this-microphone = Use this microphone
sound-pop-play-sound-here = Play sound here
sound-pop-no-output = No output
sound-pop-sound = Sound
sound-pop-sound-settings = Sound settings
sound-pop-reading = Reading…
sound-pop-no-sound-devices = No sound devices
sound-pop-output = Output
sound-pop-input = Input
sound-pop-apps = Apps
sound-pop-plays-on = Plays on { $device }
sound-pop-plays-on-move = Plays on { $device } · click to move it to { $next }
sound-pop-muted-device = { $device } · muted

## Panel styles

style-surface = Surface
style-primary = Primary
style-secondary = Secondary
style-tertiary = Tertiary
style-primary-container = Primary container
style-secondary-container = Secondary container
style-tertiary-container = Tertiary container
style-surface-low = Surface low
style-surface-high = Surface high
style-surface-highest = Surface highest
style-error = Error
style-outline = Outline

## The session

sys-your-compositor = your compositor

## The system tray

tray-status = Status
tray-chat = Chat
tray-sync = Sync
tray-games = Games
tray-open-chat = Open Chat
tray-start-with-the-computer = Start with the computer
tray-online = Online
tray-away = Away
tray-check-for-updates = Check for updates
tray-quit = Quit

## Tray menus

tray-ui-no-menu = No menu
tray-ui-open-folder = Open folder
tray-ui-back = Back

## Shared pieces: dates, calendars, lists

ui-join = Join
ui-join-meeting = Join Meeting
ui-join-service = Join { $service }
ui-downloads = Downloads
ui-trash = Trash
ui-back = Back
ui-nothing-to-show = Nothing to show
ui-close = Close
ui-back-to-this-month = Back to this month
ui-today = Today
ui-nothing-on-this-day = Nothing on this day
ui-all-day = All day
ui-open = Open
ui-move-left = Move Left
ui-move-right = Move Right
ui-unpin-from-dock = Unpin from Dock
ui-pin-to-dock = Pin to Dock
# How long ago a notification or a copy came: under a minute, then minutes, then hours.
# The panel clock's weekday, month and day: a strftime pattern, keep the % codes.
clock-weekday-month-day = %a %b %-d
# The long form, for the preset that writes both names out: the weekday, day and month, as chrono's
# strftime codes (%A weekday, %-d day, %B month) in the language's order.
clock-weekday-day-month = %A %-d %B
ui-now = now
ui-minutes-short = { $minutes } min
ui-hours-short = { $hours } h
# A day without its year: "Thursday, March 5" (the desktop clock, the calendar's days).
ui-weekday-month-day = { $weekday }, { $month } { $day }
# A day's heading over its events: "Thursday 5 March".
ui-weekday-day-month = { $weekday } { $day } { $month }
# The calendar's month: "March 2026".
ui-month-year = { $month } { $year }
# The calendar's column heads, Monday first: two letters each. $day is 1 for Monday.
ui-weekday-letters = { $day ->
        [1] Mo
        [2] Tu
        [3] We
        [4] Th
        [5] Fr
        [6] Sa
       *[7] Su
    }
# Under a day's events, for those that don't fit: "3 more".
ui-more = { $count } more

## Power modes

upower-under-a-minute = under a minute
upower-minutes = { $minutes } min
upower-hours = { $hours } h
upower-hours-minutes = { $hours } h { $minutes } min

## Your picture

user-the-picture-is-empty = the picture is empty

## VPNs

vpn-it-didnt-work = it didn't work
vpn-not-signed-in = Not signed in
vpn-connected = Connected
vpn-waiting-to-be-let-in-by-the-networks-owner = Waiting to be let in by the network's owner
vpn-no-network-has-this-id = No network has this ID
vpn-connecting = Connecting…
vpn-this-users-home-folder-isnt-known = this user's home folder isn't known
vpn-the-home-folders-name-has-a-quote-in-it = the home folder's name has a quote in it
vpn-pkexec-isnt-installed = pkexec isn't installed
vpn-the-password-wasnt-given = the password wasn't given
vpn-no-such-vpn = no such VPN
vpn-office = Office
vpn-travel = Travel
vpn-connected-example-com-100-64-0-12 = Connected · example.com · 100.64.0.12
vpn-connected-10-147-20-5 = Connected · 10.147.20.5
vpn-connected-by-another = Connected · { $label } · turned on by another program
vpn-connected-label = Connected · { $label }
vpn-tailscale-needs-your-permission-first = Tailscale needs your permission first

## Wallpaper

wall-matugen-isnt-installed = matugen isn't installed
wall-matugen-failed = matugen failed

## The wallpaper picker

wall-pick-folder = Folder
wall-pick-open = Open
wall-pick-open-the-folder-in-the-file-manager = Open the folder in the file manager
wall-pick-choose = Choose…
wall-pick-pick-the-folder-with-the-file-picker = Pick the folder with the file picker
wall-pick-wallpaper-folder = Wallpaper folder
wall-pick-a-folder-used-before = A folder used before
wall-pick-a-usual-place-for-wallpapers = A usual place for wallpapers
wall-pick-this-folder-doesnt-exist = This folder doesn't exist.
wall-pick-looking-for-pictures = Looking for pictures…
wall-pick-no-jpeg-png-or-webp-pictures-here-or-in-its-subf = No JPEG, PNG or WebP pictures here or in its subfolders one level down.
wall-pick-find-by-name = Find by name…
wall-pick-pictures = { $count ->
        [one] 1 picture
       *[other] { $count } pictures
    }
wall-pick-pictures-inside = { $count ->
        [one] 1 picture
       *[other] { $count } pictures
    }, some in { $folders ->
        [one] a folder
       *[other] { $folders } folders
    } inside

## Weather

weather-clear = Clear
weather-mostly-clear = Mostly clear
weather-partly-cloudy = Partly cloudy
weather-overcast = Overcast
weather-fog = Fog
weather-drizzle = Drizzle
weather-freezing-drizzle = Freezing drizzle
weather-light-rain = Light rain
weather-rain = Rain
weather-heavy-rain = Heavy rain
weather-freezing-rain = Freezing rain
weather-light-snow = Light snow
weather-snow = Snow
weather-heavy-snow = Heavy snow
weather-snow-grains = Snow grains
weather-showers = Showers
weather-heavy-showers = Heavy showers
weather-snow-showers = Snow showers
weather-thunderstorm = Thunderstorm
weather-thunderstorm-with-hail = Thunderstorm with hail
weather-cloudy = Cloudy
weather-today = Today
weather-choose-a-place-in-settings = Choose a place in Settings.
weather-reading-the-weather = Reading the weather…
weather-install-curl-to-look-up-places = Install curl to look up places.
weather-couldnt-reach-the-weather-service-check-the-conn = Couldn't reach the weather service. Check the connection and try again.
weather-couldnt-reach-the-weather-service = Couldn't reach the weather service.
weather-install-curl-to-read-the-weather = Install curl to read the weather.

## The weather pop-up

weather-ui-now = Now
weather-ui-weather = Weather
weather-ui-no-place-chosen = No place chosen
weather-ui-refresh-now = Refresh now
weather-ui-weather-from-open-meteo = Weather from Open-Meteo
weather-ui-feels-like = Feels like { $temp }
weather-ui-wind = Wind { $speed }
weather-ui-humidity = Humidity { $percent }%
weather-ui-couldnt-update = Couldn't update · last read { $ago }
weather-ui-read-ago = Read { $ago } · Open-Meteo
weather-ui-rain = Rain { $percent }%

## Starting up

wl-desktop = Desktop
wl-panel = Panel
wl-dock = Dock
wl-pop-up = Pop-up
wl-notifications = Notifications
wl-level = Level
wl-screen-dimming = Screen dimming
wl-screen-corner = Screen corner

## Settings

settings-system-user = Profile
settings-online-accounts = Online Accounts
settings-passwords = Passwords
settings-import-export = Import / Export
settings-wallpaper = Wallpaper
settings-appearance = Appearance
# The row along the top of the Appearance page: its parts. The others are its cards' titles.
settings-appearance-style-and-colors = Style and colors
settings-appearance-windows = Windows
# A page's name: it turns on the theme's colors in other programs (terminals, editors, browsers).
settings-applications = App Colors
settings-network = Network
settings-sound = Sound
settings-panels = Panels
settings-dock = Dock
settings-widgets = Widgets
settings-launcher = Launcher
settings-notifications = Notifications
settings-clipboard = Clipboard
settings-default-apps = Default Apps
settings-displays = Displays
settings-idle-lock = Idle & Lock
settings-plugins = Plugins
settings-about = About
# Links on the About page.
settings-about-docs = Docs
settings-about-report-a-problem = Report a Problem
# Over a Keys card's rows under Softcore: each row shows what a key does and Softcore's keys for it.
set-shortcuts-softcore-has-these-keys = These are Softcore's keys. Change them here.
set-shortcuts-change = Change
set-shortcuts-press-the-new-keys = Press the new keys
set-shortcuts-with-key = With { $key }
set-shortcuts-hold-a-key-with-it = Hold { $key }, Ctrl or Alt while you press the key.
set-shortcuts-no-keys = No keys
set-shortcuts-keys-already-do = { $keys } is already used for: { $what }
set-shortcuts-use-them-here = Use Them Here
set-shortcuts-keyboard-key = Keyboard's own key
settings-shortcuts = Shortcuts
settings-simple = Simple
settings-advanced = Advanced
settings-simple-folds-fine-controls-into-presets-advanced = Simple folds fine controls into presets. Advanced shows every control.
settings-all-settings = All Settings
settings-search-settings = Search settings
settings-pictures-and-drawings = Pictures and drawings
settings-launcher-icon = Launcher Icon
settings-a-new-picture = A new picture
settings-speed = Speed
settings-takes = Takes
settings-the-new-picture-replaces-the-old-at-once = The new picture replaces the old at once.
settings-the-new-picture-fades-in-over-the-old = The new picture fades in over the old.
settings-a-soft-edge-sweeps-across-left-to-right = A soft edge sweeps across, left to right.
settings-the-new-picture-comes-in-from-the-right-pushing = The new picture comes in from the right, pushing the old one out.
settings-the-new-picture-opens-from-the-middle-in-a-circl = The new picture opens from the middle in a circle.
settings-style = Style
settings-retro = Retro
settings-glass-draws-the-shell-and-every-rivet-app-on-see = Glass draws the shell and Rivetsoft's apps on see-through surfaces over a blur of what's behind.
settings-warm-beige-with-beveled-buttons-and-title-bars = Warm beige with beveled buttons and title bars that fade from blue to teal, after the desktops of the late 90s.
settings-glass = Glass
settings-tint = Tint
settings-reduce-transparency = Reduce transparency
# Switch in Settings > Appearance > Style: buttons light up under the mouse pointer.
settings-glowing-buttons = Glowing buttons
# Small line under it. Delete and Remove are button names: use the apps' own words for them.
settings-glowing-buttons-about = Main buttons glow in your accent when you point at them, and Delete and Remove glow red.
settings-retro-draws-the-shell-and-every-rivet-app-with-q = Retro draws the shell and Rivetsoft's apps with quiet outlines, hard shadows and headings on tags.
settings-retro-draws-the-shell-and-every-rivet-app-with-i = Retro draws the shell and Rivetsoft's apps with ink outlines, hard shadows and headings on tags.
settings-other-theme-colors = Other theme colors
settings-accent-only = Accent Only
settings-some = Some
settings-a-lot = A Lot
settings-accent = Accent
settings-everything-highlighted = Everything highlighted
settings-everything-else-highlighted = Everything else highlighted
settings-secondary = Secondary
settings-switches-and-quick-settings-that-are-on-the-memo = Switches and quick settings that are on, the memory bar
settings-switches-and-quick-settings-that-are-on-the-memo-2 = Switches and quick settings that are on, the memory bar, sliders, the selected item in a list
settings-tertiary = Tertiary
settings-notifications-the-battery-bar = Notifications, the battery bar
settings-notifications-the-battery-bar-running-app-dots-n = Notifications, the battery bar, running-app dots, Now Playing
settings-not-used = Not used
settings-not-on-a-panel = { $item } isn't on a panel. Add it with "Add Item" to change how it shows.
# A choice whose app or theme isn't on this computer anymore.
settings-not-installed = { $name } (Not Installed)
# A button beside a pinned Rivet app that isn't installed. Opens Rivet Manager.
settings-install-in-rivet-manager = Install in Rivet Manager
settings-update-rivets-colors = Update Rivet's Colors
settings-updates-rivets-colors-in-matugen-and-recolors-th = Updates Rivet's colors in matugen and recolors the desktop now
settings-template-updated-remaking-the-colors-now = Template updated. Remaking the colors now.
settings-template-updated-the-colors-change-the-next-time = Template updated. The colors change the next time matugen runs.
settings-this-theme-has-no-secondary-or-tertiary-color-so = This theme has no secondary or tertiary color, so Rivet makes them from the accent.
settings-font = Font
settings-text-size = Text size
settings-like-the-desktop = Like the Desktop
settings-like-the-desktop-name = Like the Desktop ({ $name })
settings-small = Small
settings-medium = Medium
settings-large = Large
settings-keep-a-history-of-what-you-copy = Keep a history of what you copy
settings-turning-this-off-forgets-every-copy-pinned-ones = Turning this off forgets every copy, pinned ones too.
settings-copies-to-keep = Copies to keep
settings-pinned-copies-dont-count-toward-this = Pinned copies don't count toward this.
settings-keep-the-history-after-a-restart = Keep the history after a restart
settings-its-saved-on-this-computer-readable-only-by-your = It's saved on this computer, readable only by your account.
settings-add-the-clipboard-item-on-the-panels-page-or-typ = Add the Clipboard item on the Panels page, or type @clip in the launcher.
settings-after-a-screenshot = After a screenshot
settings-show-a-notification = Show a Notification
settings-this-works-while-the-shell-shows-apps-notificati = This works while the shell shows apps' notifications.
settings-install-rivet-snip-to-edit-screenshots = Install Rivet Snip to edit screenshots.
settings-the-notification-goes-to-the-history-in-quick-se = The notification goes to the history in quick settings.
settings-show-apps-notifications = Show apps' notifications
settings-past-notifications-stay-in-quick-settings = Past notifications stay in quick settings.
settings-where = Where
settings-by-the-panel = By the Panel
settings-top-left = Top Left
settings-top-right = Top Right
settings-bottom-left = Bottom Left
settings-bottom-right = Bottom Right
settings-width = Width
settings-narrow = Narrow
settings-wide = Wide
settings-stays = Stays
settings-stays-for = Stays for
settings-at-most = At most
settings-on-screen =  on screen
settings-apps-that-ask-for-their-own-time-keep-it-and-urg = Apps that ask for their own time keep it, and urgent ones stay until you close them.
settings-show-volume-and-brightness-as-they-change = Show volume and brightness as they change
settings-show-caps-lock-and-num-lock-turning-on-and-off = Show Caps Lock and Num Lock turning on and off
settings-top = Top
settings-middle = Middle
settings-bottom = Bottom
settings-size = Size
settings-bar-color = Bar color
settings-like-sliders = Like Sliders
settings-primary = Primary
settings-warmth = Warmth
settings-turn-night-light-on-in-quick-settings = Turn Night Light on in quick settings.
settings-bind-these-in-your-compositors-settings = Bind these in your compositor's settings.
settings-the-launcher = The launcher
settings-quick-settings = Quick settings
settings-volume = Volume
settings-brightness = Brightness
settings-music-and-video = Music and video
settings-do-not-disturb = Do Not Disturb
settings-the-clipboard-history = The clipboard history
settings-another-wallpaper = Another wallpaper
settings-volume-up = Volume up
settings-volume-down = Volume down
settings-mute = Mute the sound
settings-brightness-up = Brightness up
settings-brightness-down = Brightness down
settings-play-pause = Play or pause
settings-next-track = Next track
settings-previous-track = Previous track
settings-random-wallpaper = Random wallpaper
settings-next-wallpaper = Next wallpaper
settings-previous-wallpaper = Previous wallpaper
settings-the-power-menu = The power menu
settings-lock-the-screen = Lock the screen
settings-show-the-dock = Show the dock
settings-icon-size = Icon size
settings-pt =  pt
settings-hide = Hide
settings-never = Never
settings-auto-hide = Auto-Hide
settings-smart-hide = Smart Hide
settings-the-dock-slides-away-until-you-move-the-pointer = The dock slides away until you move the pointer to the bottom edge.
settings-the-dock-shows-on-an-empty-workspace-and-slides = The dock shows on an empty workspace and slides away when a window opens.
settings-smart-hide-needs-niri-hyprland-or-mango-here-it = Smart Hide needs niri, Hyprland or mango; here it works like Auto-Hide.
settings-keep-windows-clear-of-the-dock = Keep windows clear of the dock
settings-a-dot-under-apps-with-windows-open = A dot under apps with windows open
settings-show-open-apps-that-arent-pinned = Show open apps that aren't pinned
settings-downloads-and-trash-at-the-end = Downloads and Trash at the end
settings-unpin = Unpin
settings-move-right = Move right
settings-move-right-2 = Move Right
settings-move-left = Move left
settings-move-left-2 = Move Left
settings-find-an-app-to-pin = Find an app to pin…
settings-pin = Pin…
settings-pin-an-app = Pin an app
settings-none-yet = None yet
settings-side = Side
settings-left = Left
settings-right = Right
settings-editing-shows-the-desktop-over-your-windows-drag = Editing shows the desktop over your windows. Drag a widget to move it and its corner to resize it.
settings-edit-widgets = Edit Widgets
settings-reset-positions = Reset Positions
settings-puts-the-widgets-back-at-their-own-sizes-on-the = Puts the widgets back at their own sizes, on the side chosen above
settings-a-screen-of-widgets-that-opens-over-your-windows = A screen of widgets that opens over your windows: apps, the calendar, what's playing and more.
settings-open-from-a-corner = Open from a corner
settings-off = Off
settings-edit-the-hud = Edit the HUD
# The button is called "Edit Image" in the notification.
settings-edit-image-opens-in = Edit Image on the notification opens the picture in { $name }.
settings-reset-the-hud = Reset the HUD
settings-puts-back-the-widgets-a-new-setup-has-where-it-h = Puts back the widgets a new setup has, where it has them
settings-to-open-it-with-a-key-bind-this-in-your-composit = To open it with a key, bind this in your compositor's settings.
settings-open-the-hud = Open the HUD
settings-open-in = Open in { $name }
# On the Widgets page, over the button below, when the weather widget has no place chosen.
settings-the-weather-widget-has-no-place-yet = The weather widget has no place yet.
# A button on the Widgets page: opens the Profile page at its Weather card.
settings-weather-place-and-units = Weather Place and Units
settings-a-panel-dock-widgets-and-wallpaper-for-wayland-d = A panel, dock, widgets and wallpaper for Wayland desktops.
settings-couldnt-save-the-style = Couldn't save the style: { $e }
# The Cursor card on Appearance: the choice that gives the cursors of the style chosen above.
settings-cursor-match-style = Match style
# Under a cursor theme that came with the computer rather than with Rivet or a plugin.
settings-cursor-system = System
# The cursor's size, beside a slider in pixels.
settings-cursor-size = Size
settings-matugen-out-of-date = Rivet's colors in matugen are out of date. Update them to get the full range.
settings-couldnt-update-matugens-template = Couldn't update matugen's template: { $e }
settings-that-picture-couldnt-be-used = That picture couldn't be used: { $e }
settings-rivet-menu-icon = Rivet Menu Icon

## Settings: browser colors

set-browser-colors-chromium-chrome-brave-edge-and-helium-can-take-t = Chromium, Chrome, Brave, Edge and Helium can take the theme's color. None of them is installed.
set-browser-colors-the-browser-changes-with-the-wallpaper-and-its-m = The browser changes with the wallpaper, and its menu says it is managed by your organization.
set-browser-colors-allow = Allow
set-browser-colors-color = Color
set-browser-colors-windows = Windows
set-browser-colors-accent = Accent
set-browser-colors-shade = Shade
set-browser-colors-as-it-is = As it is
set-browser-colors-darker = Darker
set-browser-colors-the-browser-draws-its-toolbar-a-step-lighter-tha = The browser draws its toolbar a step lighter than its window, so the toolbar stays dark gray.
set-browser-colors-the-whole-browser-window-takes-the-accent-which = The whole browser window takes the accent, which is bright under most themes.
set-browser-colors-the-browser-takes-the-color-of-the-desktops-wind = The browser takes the color of the desktop's windows, so it is dark when they are, with the accent on its buttons.
set-browser-colors-helium-keeps = Helium keeps the color of the desktop's windows, so its tabs down the side don't turn black.
# $browsers is a list of browser names, such as "Chromium and Brave".
set-browser-colors-in-the-themes-color = { $browsers } in the theme's color
set-browser-colors-password-once = Rivet asks for your password once, to be allowed to set the browser's color.
set-browser-colors-that-didnt-work = That didn't work: { $why }.
set-browser-colors-percent-darker = { $percent }% darker
set-browser-colors-percent-lighter = { $percent }% lighter

## Settings: Burrow Bubble

set-burrow-page-burrow-bubble-is-a-server-you-host-yourself-pair = Burrow Bubble is a server you host yourself. Pair this computer with it to keep Rivetsoft's apps the same on every device.
set-burrow-page-save-your-desktop-setup-to-burrow-bubble-then-pu = Save your desktop setup to Burrow Bubble, then pull it down on another computer.
set-burrow-page-open-import-export = Open Import / Export
set-burrow-page-notes-calendar-bookmarks-edit-and-terminal-sync = Notes, Calendar, Bookmarks, Edit and Terminal sync once they're installed.
set-burrow-page-sync-is-off = Sync is off.
set-burrow-page-turn-each-apps-sync-on-or-off-in-its-preferences = Turn each app's sync on or off in its Preferences or in Rivet Manager.

## Settings: colors

set-colors-from-the-wallpaper = From the Wallpaper
set-colors-a-palette = A Palette
set-colors-an-accent = An Accent
set-colors-colors-come-from-the-wallpaper-in-the-shell-and = Colors come from the wallpaper, in the shell and every app that reads the desktop's colors.
set-colors-a-ready-made-color-set-for-the-shell-and-every-r = A ready-made color set for the shell and Rivetsoft's apps.
set-colors-light-or-dark-an-accent-and-a-surface-color-for = Light or dark, an accent and a surface color, for the shell and Rivetsoft's apps.
set-colors-base = Base
set-colors-card = Card
set-colors-panel = Panel
set-colors-pop-up = Pop-up
set-colors-text = Text
set-colors-muted = Muted
set-colors-primary = Primary
set-colors-secondary = Secondary
set-colors-tertiary = Tertiary
set-colors-button = Button
set-colors-make-colors-with-matugen-when-the-wallpaper-chan = Make colors with matugen when the wallpaper changes
# In the Simple view, in place of the line above: the same switch without the program's name.
set-colors-make-colors-from-the-wallpaper = Make colors from the wallpaper
set-colors-the-shell-follows-the-colors-another-theme-tool = The shell follows the colors another theme tool sets for the desktop.
# Keep matugen: it's the program to install.
set-colors-matugen-isnt-installed-so-no-colors-are-made-pic = Install matugen to make colors from the wallpaper, or pick a palette.
set-colors-light-or-dark = Light or dark
set-colors-dark = Dark
set-colors-light = Light
set-colors-color-style = Color style
set-colors-scheme = Scheme
set-colors-contrast = Contrast
set-colors-lower-for-softer-colors-higher-for-stronger-ones = Lower for softer colors, higher for stronger ones
set-colors-made-from = Made from
set-colors-the-shared-picture = The Shared Picture
set-colors-add-rivets-colors-to-matugen = Add Rivet's Colors to matugen
set-colors-follow-system = Follow System
set-colors-accent = Accent
set-colors-surface = Surface
set-colors-tint-the-surface-with-the-accent = Tint the surface with the accent
set-colors-any-color = Any color
set-colors-from-the-accent = From the accent
set-colors-screens-picture = { $screen }'s Picture
set-colors-screen-shows-the-shared-picture = { $screen } (Shows the Shared Picture)
set-colors-rivet-apps = Rivetsoft's apps
set-colors-rivet-apps-then-change-color = Rivetsoft's apps then change color with the wallpaper, like the rest of the desktop
set-colors-couldnt-update-matugens-config = Couldn't update matugen's config: { $e }

## Settings: network and Bluetooth

set-connect-wi-fi = Wi-Fi
set-connect-wi-fi-isnt-available-on-this-computer = Wi-Fi isn't available on this computer.
set-connect-turn-wi-fi-on-to-see-networks = Turn Wi-Fi on to see networks.
set-connect-no-networks-found = No networks found.
set-connect-looking-for-networks = Looking for networks…
set-connect-look-again = Look Again
set-connect-disconnecting = Disconnecting…
set-connect-connected = Connected
set-connect-connecting = Connecting…
set-connect-not-connected = Not connected
set-connect-no-cable-plugged-in = No cable plugged in
set-connect-ethernet = Ethernet
set-connect-disconnect = Disconnect
set-connect-connect = Connect
set-connect-saved = Saved
set-connect-secured = Secured
set-connect-open = Open
set-connect-join = Join
set-connect-forget = Forget
set-connect-forgets-the-password-so-joining-asks-for-it-agai = Forgets the password, so joining asks for it again.
set-connect-password = Password
set-connect-cancel = Cancel
set-connect-no-bluetooth-adapter-was-found-on-this-computer = No Bluetooth adapter was found on this computer.
set-connect-turn-bluetooth-on-to-see-devices = Turn Bluetooth on to see devices.
set-connect-none-paired-yet-pair-one-from-the-devices-nearby = None paired yet. Pair one from the devices nearby.
set-connect-looking-for-devices = Looking for devices…
set-connect-none-found-make-the-device-discoverable-then-loo = None found. Make the device discoverable, then look again.
set-connect-looking = Looking…
set-connect-pairing = Pairing…
set-connect-pair = Pair
set-connect-removes-the-pairing-so-the-device-has-to-be-pair = Removes the pairing, so the device has to be paired again.
set-connect-gbps = { $speed } Gb/s
set-connect-mbps = { $speed } Mb/s
set-connect-ethernet-device = Ethernet ({ $device })
# Button on a network's or device's row: opens its settings under it.
set-net-details = Details
# Switch in a connection's details.
set-net-join-by-itself = Connect automatically
# A connection that is paid for by how much is used.
set-net-metered = Metered
# Tooltip.
set-net-apps-that-check-hold-back-big-downloads-on-a-metered = Apps that check hold back big downloads on a metered connection.
set-net-automatic = Automatic
set-net-automatic-dhcp = Automatic (DHCP)
# A choice for IPv4 and IPv6: the person types the addresses.
set-net-manual = Manual
set-net-off = Off
set-net-yes = Yes
set-net-no = No
set-net-none = None
# An IP address.
set-net-address = Address
set-net-gateway = Gateway
set-net-dns-servers = DNS servers
# Greyed-out words in the empty DNS servers field: the network's own servers are used.
set-net-from-the-network = From the network
set-net-proxy = Proxy
# The web address of a proxy's setup (PAC) file.
set-net-setup-address = Setup address
# Tooltip.
set-net-where-the-proxys-setup-file-is-empty-the-network-s = The address of the proxy's setup file. Leave it empty to use the network's.
# Button.
set-net-apply = Apply
# Button: shows a Wi-Fi network as a QR code.
set-net-share = Share
# Button: closes a connection's details.
set-net-close = Close
# Tooltip.
set-net-shows-a-code-a-phones-camera-reads-to-join = Shows a code a phone's camera reads to join.
# What a screen reader calls the QR code. { $name } is the network's name.
set-net-code-to-join = Code to join { $name }
# Under the QR code. { $name } is the network's name.
set-net-point-a-phones-camera-at-the-code-to-join = Point a phone's camera at the code to join { $name }.
# Button under the list of Wi-Fi networks.
set-net-join-another-network = Join Another Network
# Tooltip.
set-net-for-a-network-that-hides-its-name-or-signs-you-in = For a network that hides its name or signs you in with a username.
set-net-network-name = Network name
set-net-security = Security
# A choice of Wi-Fi security.
set-net-password-wpa3-only = Password, WPA3 only
# A choice of Wi-Fi security: WPA2 or WPA3 Enterprise, as at a university or an office.
set-net-enterprise = Enterprise
# Label of a list: PEAP, TTLS, or a certificate.
set-net-sign-in-with = Sign in with
set-net-a-certificate-tls = A certificate (TLS)
# Label of a list: MSCHAPv2 or PAP.
set-net-password-sent-as = Password sent as
set-net-username = Username
# A file.
set-net-your-certificate = Your certificate
# A file: the private key that goes with the certificate.
set-net-your-key = Your key
set-net-keys-password = Key's password
# A file the network's owner hands out.
set-net-networks-certificate = Network's certificate
# Tooltip of a folder button.
set-net-choose-a-file = Choose a file
set-net-without-its-certificate-the-network-isnt-checked-bef = Without its certificate, the network isn't checked before your password is sent.
set-net-hotspot = Hotspot
# Greyed-out words in the hotspot's empty password field.
set-net-8-characters-or-more = 8 characters or more
set-net-shares-this-computers-connection-wi-fi-leaves-its-ow = Shares this computer's connection. Wi-Fi leaves its own network while the hotspot is on.
# After "Connected · " on a Bluetooth device's row.
set-bt-battery = Battery { $pct }%
# Switch in a Bluetooth device's details.
set-bt-connect-by-itself = Connect automatically
# Tooltip.
set-bt-the-device-connects-when-its-on-and-in-range = The device connects without asking when it's on and in range.
# While pairing. { $name } is the device, { $code } six digits.
set-bt-does-name-show-code = Does { $name } show { $code }?
# Button.
set-bt-dont-pair = Don't Pair
# While pairing a keyboard. { $code } is digits to type on it.
set-bt-type-code-on-name-then-press-enter = Type { $code } on { $name }, then press Enter there.
# Greyed-out words in an empty field.
set-bt-the-devices-pin = The device's PIN, often 0000
# Greyed-out words in an empty field.
set-bt-the-code-the-device-shows = The code the device shows
# Label of a headset's list of sound profiles.
set-bt-sound = Sound
# Button, and the file picker's title.
set-bt-send-a-file = Send a File
# bluez-obex and bluez-obexd are packages' names: keep them as they are.
set-bt-install-bluez-obex-to-send-files = Install bluez-obex (bluez-obexd on some systems) to send files.
set-bt-sending = Sending…
set-bt-sending-pct = Sending… { $pct }%
set-bt-sent = Sent.

## Settings: controls

set-controls-reset = Reset
set-controls-copy = Copy

## Settings: default apps

set-default-apps-none-chosen = None chosen
set-default-apps-every-app-that-opens-links-and-files-follows-the = Every app that opens links and files follows these, not only Rivet's.
# $lower is the kind of app as the list names it, in lowercase ("web browser"). The row's own name is beside it, so it can be left out.
set-default-apps-no-app-installed = No { $lower } app installed
set-default-apps-couldnt-change = Couldn't change the default { $lower }: { $e }.

## Settings: screens

set-displays-changes-not-kept-the-screens-are-back-as-they-we = Changes not kept. The screens are back as they were.
set-displays-keep-these-display-settings = Keep these display settings?
set-displays-keep-within = After you apply, keep the changes within { $n } seconds or they're undone.
set-displays-go-back = Go Back
set-displays-keep = Keep
set-displays-kept = Kept.
set-displays-no-screens-found = No screens found.
set-displays-arrangement = Arrangement
set-displays-off = Off
set-displays-two-screens-overlap-drag-them-apart-then-apply = Two screens overlap. Drag them apart, then apply.
set-displays-drag-each-screen-to-where-it-sits-on-your-desk-o = Drag each screen to where it sits on your desk, or move it with Alt and the arrow keys.
set-displays-use-this-screen = Use this screen
set-displays-your-only-active-screen-cant-be-turned-off = Your only active screen can't be turned off
set-displays-resolution = Resolution
# After a screen size in a list, with two spaces before it: "2560 × 1440  (Its Own)".
set-displays-its-own = {"  "}(Its Own)
set-displays-refresh-rate = Refresh rate
set-displays-scale = Scale
set-displays-rotation = Rotation
set-displays-none = None
set-displays-variable-refresh-rate = Variable refresh rate
set-displays-matches-the-screen-to-the-apps-frame-rate-freesy = Matches the screen to the app's frame rate (FreeSync, G-Sync)
set-displays-apply = Apply
set-displays-reset = Reset
set-displays-discard-unapplied-changes = Discard unapplied changes
set-displays-set-them-in = Screens can be set here on niri and Hyprland. This session runs { $comp }, so set them in { $comp }'s own settings.
set-displays-goes-back-in = Goes back in { $n } { $n ->
    [one] second
   *[other] seconds
}.
set-displays-screen-n = Screen { $n }
set-displays-alt-and-arrows-move-it = Alt and the arrow keys move it
set-displays-looks-like = Looks like { $w } × { $h }
set-displays-doesnt-include = { $file } doesn't include { $ours } yet, so nothing set here would show.
set-displays-add-the-include = Add the Include to { $file }
set-displays-added-original-saved = Added. The original is saved as { $file }.rivet-backup.
set-displays-adds-one-line = Adds one line to the end of { $file }, after saving a copy of it.
set-displays-leave-the-screens-to = Leave the Screens to { $comp }
set-displays-stop-setting-screens-here = Stop setting screens here and let { $comp } manage them again
set-displays-sets-the-screens-again = { $comp } sets the screens again.
set-displays-hz = { $hz } Hz
set-displays-hdr = HDR
set-displays-show-hdr = Show this screen in HDR
set-displays-hdr-unavailable = HDR isn't available: { $why }
set-displays-sdr-white = SDR white
set-displays-sdr-white-help = How bright white is, in nits, in windows that aren't HDR. 203 is usual.
set-displays-color-profile = Color profile
set-displays-color-profiles = Color profiles
set-displays-no-profile = None
set-displays-choose-profile = Choose a Profile
set-displays-clear-profile = Clear
set-displays-profile-unused = The profile isn't in use: { $why }
set-displays-profile-path = A profile with a quotation mark in its path can't be used. Rename it.
set-displays-turn-off = Turn Screens Off
set-displays-turn-off-help = A key or the pointer turns them back on.
set-night-schedule = Turns on
set-night-by-hand = By hand
set-night-sunset-to-sunrise = Sunset to sunrise
set-night-set-times = Set times
set-night-place = Place
set-night-choose-place = Choose a Place
set-night-change-place = Change Place
set-night-from = From
set-night-until = Until
set-night-other-program = { $program } is running, so Night Light leaves the screens to it.

## Settings: icons

set-icon-pick-icon-theme = Icon theme
set-icon-pick-used-for-apps-in-the-dock-launcher-panels-and-tr = Used for apps in the dock, launcher, panels and tray.
set-dynamic-icons-on = Icons on matching tiles, in your colors
set-dynamic-icons-hint = Becomes the icon theme for Rivetsoft's apps and for GTK and Qt apps, and changes with the wallpaper and accent.
set-dynamic-icons-shape = Shape
set-dynamic-icons-finish = Finish
set-dynamic-icons-strength = Strength
set-dynamic-icons-tile-color = Tile color
set-dynamic-icons-app-icons = App icons
set-dynamic-icons-folders-and-files = Folders and files
set-dynamic-icons-match-style = Match style
set-dynamic-icons-squircle = Squircle
set-dynamic-icons-circle = Circle
set-dynamic-icons-rounded = Rounded
set-dynamic-icons-square = Square
# A tile shape: a square with sharp corners, as Aged Beige draws its icons.
set-dynamic-icons-block = Block
set-dynamic-icons-flat = Flat
set-dynamic-icons-shaded = Shaded
set-dynamic-icons-lit-edge = Lit edge
set-dynamic-icons-raised = Raised
set-dynamic-icons-ink = Ink
# A tile finish: two-tone edges, light on the top and left and dark on the bottom and right, like an old desktop's buttons.
set-dynamic-icons-bevel = Bevel
set-dynamic-icons-accent = Accent
set-dynamic-icons-apps-own-color = App's own color
set-dynamic-icons-ring = Ring
set-dynamic-icons-full-color = Full color
set-dynamic-icons-tinted = Tinted
set-dynamic-icons-on-tiles = On tiles
set-dynamic-icons-in-color = In color

## Settings: Idle & Lock

set-idle-lock-never = Never
set-idle-lock-1-minute = 1 minute
set-idle-lock-1-hour = 1 hour
set-idle-lock-dim-the-screen = Dim the screen
set-idle-lock-lock = Lock
set-idle-lock-turn-the-screens-off = Turn the screens off
set-idle-lock-suspend = Suspend
set-idle-lock-nothing-happens-when-idle = Nothing happens when idle.
set-idle-lock-let-rivet-shell-handle-idle = Let Rivet Shell handle idle
set-idle-lock-each-step-counts-from-your-last-key-press-or-mou = Each step counts from your last key press or mouse move. Playing video and Keep Awake hold them off.
set-idle-lock-timing = Timing
set-idle-lock-not-while-music-or-a-video-plays = Not while music or a video plays
set-idle-lock-any-player-that-shows-in-now-playing-counts = Any player that shows in Now Playing counts.
set-idle-lock-lock-before-the-computer-sleeps = Lock before the computer sleeps
set-idle-lock-lock-with = Lock with
set-idle-lock-another-program = Another Program
set-idle-lock-layout = Layout
set-idle-lock-shows = Shows
set-idle-lock-wallpaper = Wallpaper
set-idle-lock-message = Message
set-idle-lock-back-at-2 = Back at 2
set-idle-lock-these-follow-the-style-chosen-on-the-appearance = These follow the style chosen on the Appearance page.
set-idle-lock-show-the-date = Show the date
set-idle-lock-show-your-picture-and-name = Show your picture and name
set-idle-lock-show-the-battery = Show the battery
set-idle-lock-show-whats-playing = Show what's playing
set-idle-lock-anyone-at-the-computer-can-pause-or-skip-it-with = Anyone at the computer can pause or skip it without unlocking.
set-idle-lock-show-suspend-restart-and-shut-down-buttons = Show suspend, restart and shut down buttons
set-idle-lock-blur-the-wallpaper = Blur the wallpaper
set-idle-lock-darken-the-wallpaper = Darken the wallpaper
set-idle-lock-shown-on-the-lock-screen-and-the-login-screen-su = Shown on the lock screen and the login screen, such as who to call if this computer is found.
set-idle-lock-try-it = Try It
set-idle-lock-shows-the-lock-screen-without-locking-anything-p = Shows the lock screen without locking anything. Press Escape to leave.
set-idle-lock-command = Command
set-idle-lock-use-a-locker-that-stays-open-until-you-unlock-sw = Use a locker that stays open until you unlock (swaylock without -f).
set-idle-lock-ask-for-the-password-when-an-app-needs-administr = Ask for the password when an app needs administrator rights
set-idle-lock-if-another-password-prompt-is-already-running-it = If another password prompt is already running, it asks instead.
set-idle-lock-bind-this-in-your-compositors-settings = Bind this in your compositor's settings.
set-idle-lock-lock-the-screen = Lock the screen
set-idle-lock-loginctl-lock-session-does-the-same-while-the-sh = loginctl lock-session does the same, while the shell runs.
set-idle-lock-also-running = { $d } is also running, so each step would happen twice. Stop { $d }, or turn this off and let { $d } handle idle.
set-idle-lock-seconds = { $n } seconds
set-idle-lock-min-s = { $min } min { $s } s
set-idle-lock-minutes = { $n } minutes
set-idle-lock-hours = { $n } hours
set-idle-lock-at-min = { $n } min
set-idle-lock-at-s = { $n } s
# One step of what idle does and when: "dims at 4 min". The steps are joined into one sentence, so
# each starts in lowercase (the first letter of the sentence is made a capital).
set-idle-lock-step-at = { $step ->
    [dim] dims
    [lock] locks
    [off] turns the screen off
   *[suspend] suspends
} at { $time }
# The steps joined: "Dims at 4 min, locks at 5 min and turns the screen off at 10 min."
set-idle-lock-timing-sentence = { $steps }.

## Settings: panel items' options

set-item-opts-the-launchers-symbol = The launcher's symbol
set-item-opts-the-rivet-menus-symbol-and-the-items-width = The Rivet menu's symbol and the item's width
set-item-opts-how-the-clock-shows = How the clock shows
set-item-opts-how-the-workspaces-show = How the workspaces show
set-item-opts-what-the-ai-item-reads-and-shows = What the AI item reads and shows
set-item-opts-the-weathers-place-and-units = The weather's place and units
set-item-opts-how-apps-tray-icons-show = How apps' tray icons show
set-item-opts-what-the-dock-item-shows = What the dock item shows
set-item-opts-what-now-playing-shows-and-does = What Now Playing shows and does
set-item-opts-how-the-volume-shows = How the volume shows
set-item-opts-how-the-brightness-shows = How the brightness shows
set-item-opts-how-the-battery-shows = How the battery shows
set-item-opts-how-the-power-menu-shows = How the power menu shows
set-item-opts-the-quick-settings-symbol = The quick settings' symbol
set-item-opts-options = Options
set-item-opts-item-options = Item options
set-item-opts-icon = Icon
set-item-opts-colored = Colored
set-item-opts-solid = Solid
set-item-opts-highlight = Highlight
set-item-opts-solid-draws-the-icon-in-the-panels-text-color-hi = Solid draws the icon in the panel's text color. Highlight draws it in the accent color.
set-item-opts-icons = Icons
set-item-opts-solid-draws-icons-in-the-panels-text-color-highl = Solid draws icons in the panel's text color. Highlight draws them in the accent color.
set-item-opts-shows = Shows
set-item-opts-show-passive-icons = Show passive icons
set-item-opts-icons-for-apps-with-nothing-to-tell-you-right-no = Icons for apps with nothing to tell you right now
set-item-opts-some-older-apps-icons-only-show-if-xembed-sni-pr = Some older apps' icons only show if xembed-sni-proxy is installed.
set-item-opts-open-apps-too = Open apps too
set-item-opts-after-the-pinned-ones = After the pinned ones
set-item-opts-a-dot-under-open-apps = A dot under open apps
set-item-opts-shows-the-docks-apps-pinning-or-moving-one-here = Shows the dock's apps. Pinning or moving one here changes the dock too.
set-item-opts-behavior = Behavior
set-item-opts-scroll-to-change-the-volume = Scroll to change the volume
set-item-opts-over-the-item-in-steps-of-5 = Over the item, in steps of 5%
set-item-opts-click-to-mute-or-unmute-the-volume-slider-is-in = Click to mute or unmute. The volume slider is in quick settings.
set-item-opts-scroll-to-change-the-brightness = Scroll to change the brightness
set-item-opts-over-the-item = Over the item
set-item-opts-shows-only-on-screens-with-adjustable-brightness = Shows only on screens with adjustable brightness, such as a laptop's.
# Two spaces before the sample, as before.
set-item-opts-shows-as = Shows as  { $text }
set-item-opts-hide-while-charged = Hide while charged
set-item-opts-hidden-when-plugged-in-and-full = Hidden when plugged in and full
set-item-opts-turns-red-at-15-when-not-charging = Turns red at 15% when not charging.
set-item-opts-symbol = Symbol
set-item-opts-panel-item-options = Panel item options
set-item-opts-your-systems-logo-or-the-grid-if-the-icon-theme = Your system's logo, or the grid if the icon theme has none.
set-item-opts-choose = Choose…
set-item-opts-icon-name-or-picture = Icon name or picture
set-item-opts-an-icon-name-such-as-start-here-or-a-picture-it = An icon name such as start-here, or a picture. It keeps its own colors.
set-item-opts-your-systems-logo-or-the-rivet-if-the-icon-theme = Your system's logo, or the rivet if the icon theme has none.
set-item-opts-widest = Widest
set-item-opts-pt =  pt
set-item-opts-menus-that-dont-fit-go-under = Menus that don't fit go under ».
set-item-opts-format = Format
set-item-opts-custom = Custom
set-item-opts-clock-format = Clock format
set-item-opts-h-hour-i-m-p-12-hour-m-minute-a-day-b-month-d-da = %H hour  ·  %-I:%M %p 12-hour  ·  %M minute  ·  %a day  ·  %b month  ·  %-d date  ·  %Y year
set-item-opts-not-a-pattern-the-clock-can-show = Not a pattern the clock can show
set-item-opts-cover = Cover
set-item-opts-the-players-icon-when-a-track-has-none = The player's icon when a track has none
set-item-opts-progress-line = Progress line
set-item-opts-previous-and-next-buttons = Previous and next buttons
set-item-opts-visualizer = Visualizer
set-item-opts-bars-that-move-with-the-sound = Bars that move with the sound
set-item-opts-install-pw-record-part-of-pipewire-to-show-a-vis = Install pw-record (part of PipeWire) to show a visualizer.
set-item-opts-hide-while-paused = Hide while paused
set-item-opts-click = Click
set-item-opts-opens-the-player = Opens the Player
set-item-opts-plays-or-pauses = Plays or Pauses
set-item-opts-a-middle-click-always-plays-or-pauses = A middle click always plays or pauses.
set-item-opts-scroll = Scroll
set-item-opts-indicator = Indicator
set-item-opts-each-shows-its = Each shows its
set-item-opts-name = Name
set-item-opts-number = Number
set-item-opts-workspaces-without-a-name-show-their-number = Workspaces without a name show their number.
set-item-opts-hide-empty-workspaces = Hide empty workspaces
set-item-opts-the-one-youre-on-always-shows = The one you're on always shows
set-item-opts-scroll-to-switch = Scroll to switch
set-item-opts-one-workspace-per-step = One workspace per step
set-item-opts-menu-layout = Menu layout
set-item-opts-a-list-under-the-item = A list under the item.
set-item-opts-a-dialog-in-the-middle-of-the-screen = A dialog in the middle of the screen, with your name and a line about each action.
set-item-opts-restart-and-shut-down-count-down = Log Out asks first. Restart and Shut Down count down from 30 seconds.
set-item-opts-a-compact-row-of-symbols-under-the-item = A compact row of symbols under the item.
set-item-opts-ask-before-leaving = Ask before leaving
set-item-opts-log-out-restart-and-shut-down-need-a-second-clic = Log out, restart and shut down need a second click
set-item-opts-read-the-usage-of = Read the usage of
set-item-opts-hermes-agent = Hermes Agent
set-item-opts-its-last-7-days-when-its-installed = Its last 7 days, when it's installed.
set-item-opts-the-panel-shows = The panel shows
set-item-opts-used = Used
set-item-opts-left = Left
set-item-opts-unpin-all = Unpin All
set-item-opts-with-none-pinned-show = With none pinned, show:
set-item-opts-pin-limits-from-the-items-popup-with-none-pinned = Pin limits from the item's popup. With none pinned, show:
set-item-opts-the-most-used-limit = The Most Used Limit
set-item-opts-with-none-pinned-show-2 = With none pinned, show
set-item-opts-pinned-limits-first = { $n } pinned { $n ->
    [one] limit
   *[other] limits
} first
set-item-opts-keys-go-in = OpenRouter and DeepSeek keys go in { $file }.
set-item-opts-most-used-limit = { $provider }'s Most Used Limit

## Settings: the launcher

set-launcher-apps-as = Apps as
set-launcher-grid = Grid
set-launcher-list = List
set-launcher-opens = Opens
set-launcher-in-the-middle = In the Middle
set-launcher-from-the-panel = From the Panel
set-launcher-size = Size
set-launcher-small = Small
set-launcher-medium = Medium
set-launcher-large = Large
set-launcher-icons = Icons
set-launcher-pt =  pt
set-launcher-from-the-size = From the size
set-launcher-rows = Rows
set-launcher-fewer-show-when-the-screen-is-too-short-for-them = Fewer show when the screen is too short for them.
set-launcher-columns = Columns
set-launcher-mark-flatpak-snap-and-appimage-apps = Mark Flatpak, Snap and AppImage apps
set-launcher-opens-from-the-panel-you-clicked-opened-with-a-k = Opens from the panel you clicked. Opened with a key, it comes from the first panel.
set-launcher-font = Font
set-launcher-the-rest-of-the-shell-uses-the-font-set-in-appea = The rest of the shell uses the font set in Appearance.
set-launcher-show-favorites-above-the-apps = Show favorites above the apps
set-launcher-in-the-launcher-press-ctrl-d-on-an-app-right-cli = In the launcher, press Ctrl+D on an app, right-click it or click its star to add it.
set-launcher-answer-sums = Answer sums
set-launcher-type-12-4-or-3-5-2-then-press-enter-to-copy-the = Type 12*4 or (3+5)/2, then press Enter to copy the answer.
set-launcher-dim-the-screen = Dim the screen
set-launcher-only-when-the-launcher-opens-in-the-middle = Only when the launcher opens in the middle.
set-launcher-bind-this-in-your-compositors-settings = Bind this in your compositor's settings.
set-launcher-open-the-launcher = Open the launcher
set-launcher-show = Show
set-launcher-show-app = Show { $name }
set-launcher-find-an-app-to-hide = Find an app to hide…
set-launcher-hide = Hide…
set-launcher-hide-an-app = Hide an app
set-launcher-or-right-click-an-app-in-the-launcher = Or right-click an app in the launcher.
set-launcher-find-files = Find files by name and by what's in them
set-launcher-find-looks-in = Looks in Documents, Desktop, Downloads and your Rivet Notes vaults, and keeps what it reads on this computer.
set-launcher-find-also = Also look in
set-launcher-find-leave-out = Leave out
set-launcher-find-add-folder = Add Folder…
set-launcher-find-leave-out-folder = Leave Out a Folder…
set-launcher-find-remove-folder = Remove { $folder }
set-launcher-find-add-folder-title = Folder to Look In
set-launcher-find-leave-out-title = Folder to Leave Out
set-launcher-find-rebuild = Rebuild Index
set-launcher-find-reading = Reading files: { $left } to go
set-launcher-find-on-battery = Paused on battery
set-launcher-find-busy = Paused while the computer is busy
set-launcher-find-full = The index is full at { $size }: new files are found by name only.
set-launcher-find-ready = { $files ->
        [one] 1 file
       *[other] { $files } files
    } indexed, { $size }

## Settings: panel and dock look

set-look-opts-accents = Accents
set-look-opts-containers = Containers
set-look-opts-surfaces = Surfaces
set-look-opts-other = Other
set-look-opts-shape = Shape
set-look-opts-corners = Corners
set-look-opts-pt =  pt
set-look-opts-opacity = Opacity
set-look-opts-outline = Outline
set-look-opts-turned-off-under-borders = Turned off under Borders.
set-look-opts-always-on-in-retro = Always on in Retro.
set-look-opts-on = On
set-look-opts-off = Off
set-look-opts-popups = Popups
set-look-opts-float = Float
set-look-opts-attached = Attached
set-look-opts-whether-menus-and-popups-float-off-the-panel-or = Whether menus and popups float off the panel or join it
set-look-opts-color = Color
set-look-opts-background = Background
set-look-opts-tint = Tint
set-look-opts-how-much-of-the-background-color-the-surface-tak = How much of the background color the surface takes
set-look-opts-highlight = Highlight
set-look-opts-reset-all = Reset All
set-look-opts-look = Look
set-look-opts-every-panel-and-the-dock-use-this-look-unless-yo = Every panel and the dock use this look unless you give one its own on its page.
set-look-opts-every-row-back-to = Every row back to { $parent }
set-look-opts-colors = Colors
set-look-opts-default = Default
set-look-opts-blur-whats-behind-them = Blur what's behind them
set-look-opts-when-theyre-see-through-on-compositors-that-can = When they're see-through, on compositors that can blur, such as Softcore.
set-look-opts-outlines = Outlines
set-look-opts-panels-and-the-dock-pop-ups-and-menus-and-window = Panels and the dock, pop-ups and menus, and windows under Softcore.
set-look-opts-panels = Panels
set-look-opts-panels-and-the-dock = Panels and the dock.
set-look-opts-popups-and-menus = Popups and menus
set-look-opts-quick-settings-the-launcher-notifications-and-th = Quick settings, the launcher, notifications and the volume and brightness display too.
set-look-opts-windows = Windows
set-look-opts-light-that-follows-the-pointer = Light that follows the pointer
set-look-opts-on-the-panels = On the panels
set-look-opts-a-sweep-now-and-then = A light sweep now and then
set-look-opts-rests-on-battery-and-in-full-screen = Rests on battery and in full screen
set-look-opts-popups-open = Pop-ups open
set-look-opts-spring-strength = Spring strength
set-look-opts-still-with-animations-off = Still when animations are off
set-look-opts-in-retro-the-ink-line-round-each-window-modern-w = In Retro, the ink line round each window. Modern windows keep their border.
set-look-opts-starts-from-appearance-what-you-change-here-appl = Starts from Appearance. What you change here applies to the dock only.
set-look-opts-appearance = Appearance
set-look-opts-starts-from-appearance-what-you-change-here-appl-2 = Starts from Appearance. What you change here applies to notifications only.
set-look-opts-size = Size
set-look-opts-edge-to-edge-panels-have-square-corners = Edge-to-edge panels have square corners.
set-look-opts-size-and-spacing = Size and spacing
set-look-opts-font = Font
set-look-opts-width = Width
set-look-opts-height = Height
set-look-opts-width-or-height = Width or height
set-look-opts-symbols-and-text-keep-their-size = Symbols and text keep their size.
set-look-opts-between-items = Between items
set-look-opts-from-the-screens-edge = From the screen's edge
set-look-opts-how-far-the-panel-floats-from-the-screens-edges = How far the panel floats from the screen's edges
set-look-opts-edge-to-edge-panels-sit-on-the-edge = Edge-to-edge panels sit on the edge
set-look-opts-space-before-windows = Space before windows
set-look-opts-starts-from-appearance-what-you-change-here-appl-3 = Starts from Appearance. What you change here applies to this panel only.
set-look-opts-back-to = Back to { $parent }: { $shows }
set-look-opts-float-under = Float under { $pct }% opacity.
set-look-opts-radius-pt = { $n } pt

## Settings: pages

set-nav-your-picture-and-the-place-the-weather-is-for = Your account and your weather location
set-nav-accounts-every-rivet-app-can-use = Accounts Rivetsoft's apps can use
set-nav-saved-passwords-and-when-they-lock = Saved passwords, and when they lock
set-nav-your-own-server-and-what-the-apps-sync-with-it = Your own server, and what the apps sync with it
set-nav-your-setup-as-a-profile-export-it-import-one-or = Your setup, saved to a file: export it, import one, or keep it on Burrow Bubble
set-nav-the-desktop-picture-and-how-a-new-one-appears = The desktop picture and how a new one appears
set-nav-colors-text-and-the-look-of-panels-and-windows = Colors, text, and the look of panels and windows
set-nav-other-apps-that-take-the-themes-colors = Other apps that take the theme's colors
set-nav-wired-connections-and-wi-fi-networks-to-join-or = Wired connections, and Wi-Fi networks to join or forget
set-nav-devices-to-pair-connect-and-forget = Devices to pair, connect and forget
set-nav-vpn-connections-tailscale-and-zerotier = VPN connections, Tailscale and ZeroTier
set-nav-where-sound-plays-and-records-and-how-loud-each = Where sound plays and records, and how loud each app is
set-nav-the-bars-along-the-screens-edges-and-the-items-o = The bars along the screen's edges and the items on each
set-nav-pinned-and-open-apps-along-the-bottom = Pinned and open apps along the bottom
set-nav-widgets-on-the-desktop = Widgets on the desktop
set-nav-how-the-launcher-looks-and-what-it-answers-as-yo = How the launcher looks and what it answers as you type
set-nav-notifications-on-screen-volume-and-brightness-an = Notifications, and on-screen volume and brightness
set-nav-resolution-scale-rotation-and-arrangement-of-eac = Resolution, scale, arrangement and Night Light
set-nav-what-happens-when-the-computer-is-idle-and-the-l = What happens when the computer is idle, and the lock screen
set-nav-what-you-copied-lately-to-copy-again = What you copied lately, to copy again
set-nav-the-apps-that-open-links-folders-and-each-kind-o = The apps that open links, folders and each kind of file
set-nav-plugins-that-add-to-the-shell-and-commands-that = Plugins that add to the shell, and commands that run on events
set-nav-the-compositors-windows-columns-keyboard-pointer = How Softcore arranges windows, and its keyboard, pointer and keys
set-nav-settings = Settings
# The Settings window's title.
settings-window-title = Rivet Shell Settings

## Settings: palettes

set-palette-pick-all = All
set-palette-pick-dark = Dark
set-palette-pick-light = Light
set-palette-pick-none = None
set-palette-pick-the-accent-above = The accent above

## Settings: the panel editor

set-panel-editor-not-attached = Not attached
set-panel-editor-every-screen = every screen
set-panel-editor-new-panel = New Panel
set-panel-editor-new-panel-2 = +  New Panel
set-panel-editor-adds-a-panel-along-the-bottom-of-the-screen = Adds a panel along the bottom of the screen
set-panel-editor-close = Close
set-panel-editor-no-panels-add-one-to-put-the-clock-the-launcher = No panels. Add one to put the clock, the launcher and the rest along an edge of the screen.
set-panel-editor-show-the-handle = Show the handle
set-panel-editor-shows-past-the-panel-while-the-sub-panel-is-roll = Shows past the panel while the sub panel is rolled up, to mark where pausing the pointer opens it.
set-panel-editor-shape = Shape
set-panel-editor-length = Length
set-panel-editor-pt =  pt
set-panel-editor-thickness = Thickness
set-panel-editor-placed = Placed
set-panel-editor-top = Top
set-panel-editor-middle = Middle
set-panel-editor-bottom = Bottom
set-panel-editor-left = Left
set-panel-editor-center = Center
set-panel-editor-right = Right
set-panel-editor-from-the-panel = From the panel
set-panel-editor-how-far-from-the-panels-bar-it-sits-below-zero-i = How far from the panel's bar it sits. Below zero, it sits over the bar's edge.
set-panel-editor-opacity = Opacity
set-panel-editor-color = Color
set-panel-editor-name = Name
set-panel-editor-attached-to = Attached to
set-panel-editor-position = Position
set-panel-editor-floating = Floating
set-panel-editor-edge-to-edge = Edge to Edge
set-panel-editor-islands = Islands
set-panel-editor-each-group-floats-as-its-own-pill-and-clicks-bet = Each group floats as its own pill, and clicks between them reach your windows.
set-panel-editor-screen = Screen
set-panel-editor-every-screen-2 = Every Screen
set-panel-editor-fit = Fit
set-panel-editor-as-long-as-its-items-need = As long as its items need
set-panel-editor-hide = Hide
set-panel-editor-never = Never
set-panel-editor-auto-hide = Auto-Hide
set-panel-editor-smart-hide = Smart Hide
set-panel-editor-this-sub-panel-isnt-attached-to-a-panel-so-it-do = This sub panel isn't attached to a panel, so it doesn't show. Choose one to bring it back.
set-panel-editor-opening = Opening
set-panel-editor-when-opened = When opened
set-panel-editor-rolls-back-up = Rolls Back Up
set-panel-editor-stays-open = Stays Open
set-panel-editor-rolls-up-after = Rolls up after
set-panel-editor-how-long-it-stays-once-the-pointer-leaves-it = How long it stays once the pointer leaves it
set-panel-editor-how-much-of = How much of { $side ->
    [height] the screen's height
   *[width] the screen's width
} the panel takes
set-panel-editor-it-stays-open-keeping-its-room-from-windows-unti = It stays open, keeping its room from windows, until its button or its key closes it.
set-panel-editor-pause-on-that-edge-of-the-panel-or-on-the-small = Pause on that edge of the panel, or on the small handle past it
set-panel-editor-join-it-to-the-panel-like-a-drawer-pulled-out-of = Join it to the panel, like a drawer pulled out of it
set-panel-editor-match-the-panels-length-and-place = Match the panel's length and place
set-panel-editor-key = Key
set-panel-editor-bind-this-in-your-compositors-settings = Bind this in your compositor's settings.
set-panel-editor-open-or-close-it = Open or close it
# $edge is the screen edge the panel is on: the pointer pauses on the panel's far side.
set-panel-editor-open-when-the-pointer-pauses = Open when the pointer pauses { $edge ->
    [top] below
    [bottom] above
    [left] right of
   *[right] left of
} the panel
set-panel-editor-smart-hide-needs-niri-hyprland-or-mango-here-it = Smart Hide needs niri, Hyprland or mango; here it works like Auto-Hide.
set-panel-editor-smart-hide-about = The panel shows on an empty workspace and slides away when a window opens. The { $edge ->
    [top] top
    [bottom] bottom
    [left] left
   *[right] right
} edge brings it back.
set-panel-editor-add-sub-panel = Add Sub Panel
set-panel-editor-a-panel-that-rolls-out-from-under-this-one-when = A panel that rolls out from under this one when you ask for it
set-panel-editor-duplicate = Duplicate
set-panel-editor-move-earlier = Move Earlier
set-panel-editor-panels-on-the-same-edge-stack-earlier-ones-sit-c = Panels on the same edge stack; earlier ones sit closer to the edge
set-panel-editor-move-later = Move Later
set-panel-editor-remove-sub-panel = Remove Sub Panel
set-panel-editor-remove-panel = Remove Panel
set-panel-editor-items = Items
set-panel-editor-drag-to-reorder-or-move-between-zones = Drag to reorder or move between zones
set-panel-editor-opens-this-sub-panel = Opens this sub panel
set-panel-editor-not-part-of-the-shell-yet = Not part of the shell yet
set-panel-editor-remove-from-the-panel = Remove from the panel
set-panel-editor-width-drag-or-click-to-type-a-value = Width: drag, or click to type a value
set-panel-editor-put-in-a-group = Put in a group
set-panel-editor-anchored-in-the-middle = Anchored in the middle
set-panel-editor-anchor-in-the-middle = Anchor in the middle
set-panel-editor-anchor-item = Anchor { $item }
set-panel-editor-new-group = New Group
set-panel-editor-remove-from-group = Remove from Group
set-panel-editor-remove-item = Remove { $item } from the panel
set-panel-editor-empty-drop-items-here = Empty · Drop items here
set-panel-editor-add-item = +  Add Item
set-panel-editor-added = Added
set-panel-editor-opens-this-sub-panel-right-click-it-to-keep-the = Opens this sub panel. Right-click it to keep the sub panel open.
set-panel-editor-a-plugin = A plugin
set-panel-editor-items-that-dont-fit-are-hidden-from-the-middle-o = Items that don't fit are hidden from the middle out.
set-panel-editor-none = None
set-panel-editor-shade = Shade
set-panel-editor-hue = Hue
set-panel-editor-hex-code = Hex code
set-panel-editor-to-make-a-group-point-at-an-item-above-and-click = To make a group, point at an item above and click its ring.
set-panel-editor-to-move-an-item-to-another-group-click-its-numbe = To move an item to another group, click its number in the list above.
set-panel-editor-groups-that-touch-fuse-into-one-shape = Groups that touch fuse into one shape
set-panel-editor-background = Background
set-panel-editor-soft = Soft
set-panel-editor-fade = Fade
set-panel-editor-fades-the-background-to-a-darker-shade-along-the = Fades the background to a darker shade along the panel
set-panel-editor-group-background-opacity = Group background opacity
set-panel-editor-text = Text
set-panel-editor-automatic = Automatic
set-panel-editor-width = Width
set-panel-editor-height = Height
set-panel-editor-the-panels = The Panel's
set-panel-editor-its-own = Its Own
set-panel-editor-group-height = Group height
set-panel-editor-at-the-panels-height-the-group-fills-the-panel-e = At the panel's height, the group fills the panel edge to edge
set-panel-editor-size = Size
set-panel-editor-min-height = Min height
set-panel-editor-min-width = Min width
set-panel-editor-off = Off
set-panel-editor-group-min-length = Group min length
set-panel-editor-keeps-the-group-at-least-this-long = Keeps the group at least this long
set-panel-editor-align = Align
set-panel-editor-shows = Shows
set-panel-editor-all-its-items = All its items
set-panel-editor-its-first-item = Its first item
set-panel-editor-its-first-items = Its first { $n } items
set-panel-editor-group-shows = Group shows
set-panel-editor-group-of = Group of { $item }
set-panel-editor-group-n = Group { $n }
set-panel-editor-group-n-names = Group { $n } · { $names }
set-panel-editor-group-n-colon-names = Group { $n }: { $names }
set-panel-editor-the-rest-fold-behind-an-arrow = the rest fold behind an arrow
set-panel-editor-its-items-stay-on-the-panel = Its items stay on the panel
set-panel-editor-panel-n = Panel { $n }
# Between the names in a list, before the last two.
set-panel-editor-list-sep = {", "}
set-panel-editor-and = { $first } and { $last }
set-panel-editor-shares-a-row = Shares a row with { $panels }.
set-panel-editor-overlaps = Overlaps { $panels }, so it sits in the next row.
set-panel-editor-slides-away = The panel slides away until you move the pointer to the screen's { $edge ->
    [top] top
    [bottom] bottom
    [left] left
   *[right] right
} edge.
set-panel-editor-in-group = In group { $n }
set-panel-editor-under-panel = Under Panel { $n }
set-panel-editor-panel-n-edge = Panel { $n } ({ $edge })
# A small heading in capitals, over the items on the panel.
set-panel-editor-on-this-panel = ON THIS PANEL
set-panel-editor-ungroup-n = Ungroup { $n }

## Settings: plugins

set-plugins-couldnt-get-the-plugin-list = Couldn't get the plugin list.
set-plugins-get-plugins = Get Plugins
set-plugins-all = All
set-plugins-official = Official
set-plugins-third-party = Third-Party
set-plugins-third-party-2 = Third-party
set-plugins-on = On
set-plugins-turn-on = Turn On
set-plugins-installing = Installing…
set-plugins-revoked = Revoked
set-plugins-install = Install
set-plugins-view-source = View Source
set-plugins-getting-the-plugins-other-people-have-shared = Getting the plugins other people have shared…
set-plugins-try-again = Try Again
set-plugins-plugins-other-people-share-will-be-listed-here = Plugins other people share will be listed here.
set-plugins-a-plugin-can-do-anything-you-can-so-turn-on-only = A plugin can do anything you can, so turn on only ones you trust.
set-plugins-no-plugins-yet-put-one-in-your-plugins-folder-an = No plugins yet. Find some with Get Plugins.
set-plugins-working = Working…
set-plugins-remove-name = Remove { $name }
set-plugins-settings = Settings
set-plugins-on-a-panel = On a panel
set-plugins-add-to-panel = Add to Panel
set-plugins-puts-its-item-on-the-first-panel-move-it-on-the = Puts its item on the first panel. Move it on the Panels page.
set-plugins-remove-plugin = Remove Plugin
set-plugins-remove-q = Remove { $name }?
set-plugins-your-settings-for-it-are-kept = Your settings for it are kept.
# $vars are names like RIVET_CITY; $values, when there are any, comes in parentheses with its own space.
set-plugins-your-command-can-read = Your command can read { $vars }{ $values }
set-plugins-choose = Choose…
set-plugins-get-plugins-2 = Get Plugins…
set-plugins-open-plugins-folder = Open Plugins Folder
set-plugins-run-a-command-of-your-own-when-one-of-these-happ = Run a command of your own when one of these happens.
set-plugins-a-command = a command
set-plugins-command = Command
set-plugins-update-to = Update to { $version }
set-plugins-is-updated = { $name } is updated to version { $version }.
set-plugins-is-installed = { $name } is installed. Turn it on to use it.
set-plugins-is-removed = { $name } is removed.
# $app is the app a plugin works with, such as "Rivet Notes".
set-plugins-needs = Needs { $app }
set-plugins-by = by { $author }
set-plugins-version = version { $version }
set-plugins-revoked-why = Revoked: { $why }

## Settings: presets

set-presets-custom = Custom
set-presets-changed-in-advanced-pick-one-to-use-it-instead = Changed in Advanced. Pick one to use it instead.

## Settings: Import & Export

set-profiles-page-studio = Studio
set-profiles-page-laptop = Laptop
set-profiles-page-living-room = Living room
set-profiles-page-reading-the-servers-profiles = Reading the server's setups…
set-profiles-page-exporting = Exporting…
set-profiles-page-opening = Opening…
set-profiles-page-looking-for-burrow-bubble = Looking for Burrow Bubble…
set-profiles-page-profile-name = Setup name
set-profiles-page-export = Export…
set-profiles-page-import = Import…
set-profiles-page-screens-network-and-idle-times-stay-with-each-co = Screens, network and idle times stay with each computer.
set-profiles-page-export-profile = Export Setup
set-profiles-page-import-profile = Import Setup
set-profiles-page-undo = Undo
set-profiles-page-its-the-same-as-your-setup-now = It's the same as your setup now.
set-profiles-page-its-wallpaper-didnt-come-with-it-so-yours-stays = Its wallpaper didn't come with it, so yours stays.
set-profiles-page-apply = Apply
set-profiles-page-cancel = Cancel
set-profiles-page-your-setup-now-is-kept-so-you-can-undo-this = Your setup now is kept, so you can undo this.
set-profiles-page-pair-this-computer-on-the-burrow-bubble-page-to = Pair this computer to keep setups on your server.
# A button under the line above: opens the Burrow Bubble page.
set-profiles-page-open-burrow-bubble = Open Burrow Bubble
set-profiles-page-save-to-burrow-bubble = Save to Burrow Bubble
set-profiles-page-reading = Reading…
set-profiles-page-no-profiles-on-the-server-yet = No setups on the server yet.
set-profiles-page-delete-profile = Delete Setup
set-profiles-page-keep-it = Keep It
set-profiles-page-delete = Delete
set-profiles-page-preview = Preview
set-profiles-page-saving-to-burrow-bubble = Saving to Burrow Bubble…
set-profiles-page-downloading = Downloading…
set-profiles-page-deleting = Deleting…
set-profiles-page-applied-but-style = Applied { $name }, but couldn't change the style: { $e }
set-profiles-page-put-back = Put back the setup from before { $name }.
set-profiles-page-rivet-shell-profiles = Rivet Shell setups
set-profiles-page-puts-back-from-before = Puts back your setup from before { $name } was applied on { $day }.
set-profiles-page-settings-change = { $n ->
    [one] 1 setting changes
   *[other] { $n } settings change
}
# A date: "December 5, 2026".
set-profiles-page-day = { $month } { $day }, { $year }
set-profiles-page-exported = Exported { $name }.
set-profiles-page-saved-to-burrow = Saved { $name } to Burrow Bubble.
set-profiles-page-applied = Applied { $name }.
# Where a profile was made, and when: "From studio-pc · December 5, 2026".
set-profiles-page-from = From { $computer } · { $day }
set-profiles-page-apply-q = Apply { $name }?

## Settings: Softcore

set-softcore-page-remove = Remove
set-softcore-page-add = Add
set-softcore-page-no-other-bars-or-docks-are-open-type-ones-name = No other bars or docks are open. Type one's name.
set-softcore-page-a-surfaces-name-then-enter = A surface's name, then Enter
set-softcore-page-surface-name = Surface name
set-softcore-page-surface-panels = Panels
set-softcore-page-surface-dock = Dock
set-softcore-page-surface-popups = Menus and pop-ups
set-softcore-page-surface-notifications = Notifications
set-softcore-page-surface-osd = Volume and brightness pop-up
set-softcore-page-follows = Follows
set-softcore-page-set = Set
set-softcore-page-automatic = Automatic
set-softcore-page-custom = Custom
set-softcore-page-not-set = Not set
set-softcore-page-back-to-softcores-own-value = Back to Softcore's own value
set-softcore-page-try-again = Try Again
set-softcore-page-reading-softcores-settings = Reading Softcore's settings…
set-softcore-page-accent = Accent
set-softcore-page-secondary = Secondary
set-softcore-page-tertiary = Tertiary
set-softcore-page-key-bindings = Key Bindings
set-softcore-page-close-all = Close All
set-softcore-page-open-all = Open All
set-softcore-page-gaps-border-width-corners-and-shadows-are-set-un = Gaps, border width, corners and shadows are set under Window Look on the Appearance page.
set-softcore-page-one-color = One Color
set-softcore-page-two-colors = Two Colors
set-softcore-page-automatic-follows-the-theme-accent-secondary-and = Automatic follows the theme. Accent, Secondary and Tertiary stay as they are now.
set-softcore-page-leave-rivets-surfaces-out-rivet-shell-blurs-behi = Leave Rivet's surfaces out: Rivet Shell blurs behind them itself.
set-softcore-page-for-other-bars-and-docks-all-of-a-surfaces-recta = For other bars and docks. All of a surface's rectangle is blurred, so pick ones that fill theirs.
# Key bindings: "3 of your own".
set-softcore-page-of-your-own-n = { $count } of your own
set-softcore-page-no-action = No action
set-softcore-page-action = Action
set-softcore-page-remove-this-binding = Remove this binding
set-softcore-page-remove-label = Remove { $label }
set-softcore-page-no-bindings-of-your-own-yet = No bindings of your own yet.
set-softcore-page-keys = Keys
set-softcore-page-window-rules-named-workspaces-and-startup-progra = Window rules, named workspaces and startup programs are in Softcore's settings file.
set-softcore-page-settings-couldnt-be-read = Softcore's settings couldn't be read.
set-softcore-page-didnt-take-that = Softcore didn't take that: { $why }.
set-softcore-page-own-bindings-stay = Softcore's own bindings stay too, unless turned off under Keyboard.
set-softcore-page-settings-n = { $count ->
    [one] 1 setting
   *[other] { $count } settings
}
set-softcore-page-settings-changed = { $count ->
    [one] 1 setting
   *[other] { $count } settings
} · { $changed } changed

## Settings: sound

set-sound-volume = Volume
set-sound-reading = Reading…
set-sound-no-microphones-found = No microphones found.
set-sound-no-sound-devices-found = No sound devices found.
set-sound-in-use = In use
set-sound-in-use-on = In use · { $sub }
set-sound-use = Use
set-sound-records-from-this-microphone = Records from this microphone
set-sound-plays-sound-here-and-moves-the-apps-playing-to-i = Plays sound here, and moves the apps playing to it
set-sound-mute = Mute
set-sound-plays-on = Plays on
set-sound-couldnt-be-read = Sound couldn't be read: { $e }.

## Settings: apps in the theme's colors

set-themed-apps-none-of-kitty-ghostty-alacritty-foot-zed-or-btop = None of kitty, Ghostty, Alacritty, foot or Zed is installed.
set-themed-apps-each-one-turned-on-changes-with-the-wallpaper = Each one turned on changes with the wallpaper.
# Follows the sentence before it, so it starts with a space.
set-themed-apps-it-shows-in-windows-opened-after-a-change = {" "}It shows in windows opened after a change.
set-themed-apps-add-the-line = Add the Line
set-themed-apps-install-qt6ct-to-give-qt-apps-such-as-ladybird-t = Install qt6ct to give Qt apps such as Ladybird the theme's colors.
set-themed-apps-qt-apps-in-the-themes-colors = Apps built with Qt in the theme's colors
set-themed-apps-use-these-colors = Use These Colors
set-themed-apps-sets-the-color-scheme-in-qt6ct-everything-else-i = Sets the color scheme in qt6ct. Everything else in its settings stays.
set-themed-apps-qt6ct-has-colors-of-its-own-chosen = qt6ct has colors of its own chosen.
set-themed-apps-open-qt-apps-change-within-a-few-seconds-older-o = Open Qt apps change within a few seconds; older ones on their next start.
set-themed-apps-adds-line-to = Adds "{ $line }" to { $file }. Everything else in the file stays.
set-themed-apps-couldnt-add-the-line = Couldn't add the line to { $file }: { $e }
set-themed-apps-reads-the-colors-once = { $app } reads the colors once { $file } has the line "{ $line }".
set-themed-apps-session-names-qt-theme = This session names { $theme } as Qt's platform theme, so Qt apps use that instead.
set-themed-apps-couldnt-set-qt6ct = Couldn't set qt6ct's color scheme: { $e }

## Settings: you

set-user-page-choose-a-picture = Choose a Picture…
set-user-page-your-picture = Your Picture
set-user-page-remove = Remove
set-user-page-your-picture-shows-on-the-lock-screen-the-login = Your picture shows on the lock screen, the login screen and the panel's User item.
set-user-page-picture-couldnt-be-removed = The picture couldn't be removed: { $e }

## Settings: VPNs

set-vpn-page-disconnecting = Disconnecting…
set-vpn-page-connecting = Connecting…
set-vpn-page-reading = Reading…
set-vpn-page-no-vpns-yet-add-a-wireguard-or-openvpn-connectio = No VPNs yet. Add a WireGuard or OpenVPN connection to NetworkManager, or install Tailscale or ZeroTier.
set-vpn-page-connect = Connect
set-vpn-page-disconnect = Disconnect
set-vpn-page-allow = Allow
set-vpn-page-exit-node = Exit node
set-vpn-page-sends-all-of-this-computers-traffic-through-anot = Sends all of this computer's traffic through another computer on your tailnet.
set-vpn-page-none = None
set-vpn-page-join = Join
set-vpn-page-leave = Leave
set-vpn-page-not-joined = Not joined
set-vpn-page-joining = Joining…
set-vpn-page-forget = Forget
set-vpn-page-takes-the-network-off-this-list = Takes the network off this list.
# Button, and the file picker's title.
set-vpn-page-import-a-file = Import a File
# Tooltip.
set-vpn-page-a-wireguard-conf-or-openvpn-ovpn-file = A WireGuard .conf or OpenVPN .ovpn file.
# Tooltip.
set-vpn-page-a-wireguard-conf-file = A WireGuard .conf file.
set-vpn-page-none-yet-import-a-wireguard-or-openvpn-file = None yet. Import a WireGuard or OpenVPN file.
# Tooltip of Forget.
set-vpn-page-removes-the-connection-from-this-computer = Removes the connection from this computer.
# The kind of file, in the file picker.
set-vpn-page-vpn-files = VPN files
set-vpn-page-network-id = Network ID
set-vpn-page-join-network = Join Network
set-vpn-page-a-networks-id-is-16-letters-and-digits-from-whoe = A network's ID is 16 letters and digits, from whoever runs the network.
set-vpn-page-the-vpn-block-switches = The VPN block switches
# "tailscale login" is a command: keep it as is.
set-vpn-page-tailscale-login = Sign in by running "tailscale login" in a terminal.
set-vpn-page-password-once-tailscale = Rivet asks for your password once, to be allowed to turn Tailscale on and off.
set-vpn-page-password-once-zerotier = Rivet asks for your password once, to be allowed to see and join ZeroTier's networks.

## Settings: wallpaper

set-wallpaper-wallpaper-folder = Wallpaper Folder
set-wallpaper-wallpaper = Wallpaper
set-wallpaper-all-screens = All Screens
set-wallpaper-use-the-shared-picture = Use the Shared Picture
set-wallpaper-show-the-shared-wallpaper-on-this-screen = Show the shared wallpaper on this screen
set-wallpaper-shows-on-every-screen-that-doesnt-have-its-own-p = Shows on every screen that doesn't have its own picture (marked •).
set-wallpaper-shows-the-shared-picture = { $screen } shows the shared picture. Change it to give it its own.
set-wallpaper-no-wallpaper = No wallpaper
set-wallpaper-picture-not-found = Picture not found
set-wallpaper-a-plain-background = A plain background
set-wallpaper-in-the-themes-colors = In the theme's colors
set-wallpaper-change = Change…
set-wallpaper-pictures-from-the-wallpaper-folder = Pictures from the wallpaper folder
set-wallpaper-choose-a-file = Choose a File…
set-wallpaper-a-picture-from-anywhere-with-the-file-picker = A picture from anywhere, with the file picker
set-wallpaper-no-wallpaper-2 = No Wallpaper
set-wallpaper-a-plain-background-in-the-themes-colors = A plain background in the theme's colors
set-wallpaper-has-its-own-picture = { $screen } has its own picture.

## Settings: weather

set-weather-opts-place = Place
set-weather-opts-no-place-chosen-yet = No place chosen yet
set-weather-opts-city-or-town = City or town
set-weather-opts-find = Find
set-weather-opts-looking = Looking…
set-weather-opts-no-place-by-that-name-check-the-spelling-or-try = No place by that name. Check the spelling, or try a larger town nearby.
set-weather-opts-units = Units
set-weather-opts-f-mph = °F, mph
set-weather-opts-open-meteo-is-asked-for-the-weather-here-every-1 = Open-Meteo is asked for the weather here every 15 minutes.

## Settings: window look

set-window-look-borders-can-follow-the-accent-and-change-with-th = Borders can follow the accent and change with the wallpaper.
set-window-look-windows = Windows
set-window-look-focused-windows-border-in-the-accent-color = Focused window's border in the accent color
set-window-look-gaps-between-windows = Gaps between windows
set-window-look-px =  px
set-window-look-gaps-at-the-screens-edges = Gaps at the screen's edges
set-window-look-border = Border
set-window-look-rounded-corners = Rounded corners
set-window-look-unfocused-windows = Unfocused windows
set-window-look-opaque = % opaque
set-window-look-border-colors-are-on-the-softcore-page = Border colors are on the Softcore page.
set-window-look-shadows-under-windows = Shadows under windows
set-window-look-set-in-own-settings = Set gaps, borders and corners in { $comp }'s own settings.
set-window-look-set-here = Set { $comp }'s gaps, borders and corners here
set-window-look-doesnt-include = { $file } doesn't include it yet, so these don't show.
set-window-look-adds-one-line = Adds one line to the end of { $file } so these settings take effect. A copy of the original is saved first.{ $niri ->
    [yes] {" "}Needs niri 25.11 or later.
   *[no] {""}
}
set-font-pick-like-appearance = Like Appearance ({ $name })

## The items a panel can show (Settings > Panels): item-ID is its name, item-ID-about what it is.
# Keep niri, Hyprland, Sway, Softcore, Claude and Codex as they are.

item-launcher = Apps
item-launcher-about = Opens the launcher
item-workspaces = Workspaces
item-workspaces-about = niri, Hyprland or Sway's workspaces
item-window-title = Window Title
item-window-title-about = The focused window's title
item-app-menu = App Menu
item-app-menu-about = The Rivet menu, then the focused app's menus
item-clock = Clock
item-clock-about = Click for a calendar
item-media = Now Playing
item-media-about = What's playing, with its cover. Click for the player.
item-system = Processor and Memory
item-system-about = How busy the computer is
item-volume = Volume
item-volume-about = Click to mute, scroll to change the volume
item-brightness = Brightness
item-brightness-about = Scroll to change the brightness (laptops)
item-network = Network
item-network-about = Wi-Fi or wired. Click to pick a network.
item-bluetooth-about = Click to connect or pair devices
item-battery = Battery
item-battery-about = Click for the charge, time left and power mode
item-ai = AI Usage
item-ai-about = Claude, Codex and other plans' limits
item-softcore-about = This workspace's layout, title bars, gaps and display. Only on Softcore.
item-weather = Weather
item-weather-about = The sky and the temperature. Click for the forecast.
item-user = User
item-user-about = Your picture. Click to lock, log out or shut down.
item-dock = Dock
item-dock-about = Pinned and open apps, the same as the dock's
item-tray = System Tray
item-tray-about = Apps' status icons (chat, sync, games…)
item-notifications = Notifications
item-notifications-about = A bell, with a dot when there are new notifications
item-clipboard = Clipboard
item-clipboard-about = What you copied lately. Click to copy something again.
item-quick-settings = Quick Settings
item-quick-settings-about = Sliders, toggles and the notification history
item-power = Power Menu
item-power-about = Lock, suspend, log out, restart, shut down
item-spacer = Spacer
item-spacer-about = Blank space between items. Add as many as you like, each with its own width.

## The shell's events, as Settings > Plugins lists them for hooks (event-NAME).

event-start = The shell started
event-lock = The screen is being locked
event-unlock = The screen was unlocked
event-idle = An idle step was reached
event-active = Someone came back after idle
event-wallpaper = The wallpaper changed
event-colors = The desktop's colors were remade
event-style = The style switched between dark and light
event-notification = A notification arrived
event-dnd = Do Not Disturb turned on or off
event-workspace = The active workspace changed
event-media = What's playing changed
event-month = The calendar shows a month (it opened, or moved to another)

## The parts of the shell a profile holds, as Import / Export's preview lists them (area-NAME).

area-panels = Panels
area-dock = Dock
area-widgets = Widgets
area-launcher = Launcher
area-look = Look
area-wallpaper = Wallpaper
area-lock-screen = Lock screen
area-notifications = Notifications
area-plugins = Plugins

## Apps Rivet colors (Settings > Appearance), where the name or the step to take is words.
# Keep Discord, BetterDiscord, Vencord, Zed, btop, Esc, Options and rivet as they are.

themed-betterdiscord = Discord with BetterDiscord
themed-vencord = Discord with Vencord
themed-zed-tell = In Zed, choose the theme named Rivet.
themed-btop-tell = In btop, press Esc, open Options and set Color theme to rivet.
themed-betterdiscord-tell = In its settings, open Themes and turn on Rivet.
themed-vencord-tell = In its settings, open Themes and turn on Rivet.
themed-vesktop-tell = In its settings, open Themes and turn on Rivet.
themed-equibop-tell = In its settings, open Themes and turn on Rivet.
themed-alacritty-tell = In alacritty.toml, under [general], add: import = ["rivet-colors.toml"]

## The cards on Settings' pages, by their titles (section-TITLE). Search finds them by these words too.

section-rivet-menu-symbol = Rivet menu symbol
section-transition = Transition
section-style = Style
section-cursor = Cursor
section-dynamic-icons = Dynamic icons
section-color-use = Color use
section-text = Text
section-clipboard-history = Clipboard history
section-screenshots = Screenshots
section-notifications = Notifications
section-volume-and-brightness-pop-up = Volume and brightness pop-up
section-night-light = Night Light
section-keys = Keys
section-dock = Dock
section-pinned-apps = Pinned apps
section-on-the-desktop = On the desktop
section-hud = HUD
section-browser-colors = Browser colors
section-your-setup = Your setup
section-apps = Apps
section-colors = Colors
section-wired = Wired
section-wi-fi = Wi-Fi
section-my-devices = My devices
section-devices-nearby = Devices nearby
section-hotspot = Hotspot
section-default-apps = Default apps
section-displays = Displays
section-icons = Icons
section-when-idle = When idle
section-lock-screen = Lock screen
section-passwords = Passwords
section-layout = Layout
section-favorites = Favorites
section-hidden-apps = Hidden apps
section-as-you-type = As you type
section-files = Files
section-behind-the-launcher = Behind the launcher
section-panels-and-dock = Panels and dock
section-borders = Borders
section-light-and-motion = Light and motion
section-look = Look
section-notification-look = Notification look
section-handle = Handle
section-groups = Groups
section-installed = Installed
section-hooks = Hooks
section-this-computer = This computer
section-undo = Undo
section-softcore = Softcore
section-output = Output
section-input = Input
section-terminals-and-editors = Terminals and editors
section-other-apps = Other apps
section-apps-built-with-qt = Apps built with Qt
section-you = You
section-weather = Weather
section-connections = Connections
section-quick-settings = Quick settings
section-wallpaper = Wallpaper
section-window-look = Window Look

## The Simple view's presets: a row of named choices for a group of settings (preset-WORDS).

preset-default = Default
preset-solid = Solid
preset-glassy = Glassy
preset-flat = Flat
preset-plain = Plain
preset-tinted = Tinted
preset-bold = Bold
preset-on = On
preset-pop-ups-only = Pop-ups Only
preset-off = Off
preset-snug = Snug
preset-comfy = Comfy
preset-roomy = Roomy
preset-no-gaps = No Gaps
preset-gentle = Gentle
preset-vivid = Vivid
preset-expressive = Expressive
preset-muted = Muted
preset-mono = Mono
preset-frosted = Frosted
preset-clear = Clear
preset-misty = Misty
preset-compact = Compact
preset-regular = Regular
preset-full = Full
preset-fit = Fit
preset-half = Half
preset-battery-saver = Battery Saver
preset-balanced = Balanced
preset-relaxed = Relaxed
preset-lock-only = Lock Only
preset-everything = Everything
preset-essentials = Essentials
preset-clock-only = Clock Only
preset-sharp = Sharp
preset-blurred = Blurred
preset-dark = Dark
preset-slow = Slow
preset-smooth = Smooth
preset-snappy = Snappy
preset-small = Small
preset-medium = Medium
preset-large = Large
preset-brief = Brief
preset-usual = Usual
preset-long = Long
preset-as-it-is = As It Is
preset-lighter = Lighter
preset-darker = Darker
preset-like-appearance = Like Appearance
preset-shadows = Shadows
preset-blur = Blur
preset-a-new-column = A new column
preset-animations = Animations
preset-key-repeat = Key repeat
preset-cursor-size = Cursor size
preset-subtle = Subtle
preset-soft = Soft
preset-deep = Deep
preset-light = Light
preset-heavy = Heavy
preset-a-third = A Third
preset-two-thirds = Two Thirds
preset-fast = Fast

## The headings over Settings' sidebar (nav-NAME).

nav-account = Account
nav-connections = Connections
nav-look = Look
nav-desktop = Desktop
nav-system = System

## What Settings' search finds. find-SLUG is a setting's name as the results list it;
# find-SLUG-words are other words people may type for it: write the words someone would search
# with in your language (lowercase, any order). The English ones are found as well.

find-wi-fi = Wi-Fi
find-wi-fi-words = wifi wireless network internet join connect password ssid forget
find-wired-connection = Wired connection
find-wired-connection-words = ethernet cable lan network address ip speed connect disconnect
find-bluetooth = Bluetooth
find-bluetooth-words = wireless turn on off adapter
find-paired-devices = Paired devices
find-paired-devices-words = bluetooth headphones keyboard mouse connect disconnect forget battery trust sound profile send file
find-pair-a-device = Pair a device
find-pair-a-device-words = bluetooth new discover scan look pin passkey code
find-vpn-connections = VPN connections
find-vpn-connections-words = wireguard openvpn networkmanager connect disconnect private tunnel import conf ovpn file forget
find-join-another-network = Join another network
find-join-another-network-words = hidden enterprise wpa2 wpa3 peap ttls tls certificate eduroam username
find-network-details = Network details
find-network-details-words = ipv4 ipv6 dhcp manual static address gateway dns proxy metered automatic share qr code
find-hotspot = Hotspot
find-hotspot-words = share internet connection tether access point wifi qr code
find-tailscale = Tailscale
find-tailscale-words = vpn tailnet exit node connect
find-zerotier-networks = ZeroTier networks
find-zerotier-networks-words = vpn join leave network id
find-the-vpn-in-quick-settings = The VPN in quick settings
find-the-vpn-in-quick-settings-words = block toggle tile switch which
find-sound-output-and-volume = Sound output and volume
find-sound-output-and-volume-words = speaker headphones audio loud mute device hdmi
find-microphone = Microphone
find-microphone-words = sound input record audio mute level
find-volume-of-each-app = Volume of each app
find-volume-of-each-app-words = sound mixer audio per application move output
find-wallpaper = Wallpaper
find-wallpaper-words = background picture image photo desktop
find-wallpaper-folder = Wallpaper folder
find-wallpaper-folder-words = directory pictures path choose picker browse recent
find-choose-a-picture = Choose a picture
find-choose-a-picture-words = file picker browse any image
find-no-wallpaper = No wallpaper
find-no-wallpaper-words = plain background solid colour color none
find-borders-panels-popups-and-menus-windows = Borders: panels, popups and menus, windows
find-borders-panels-popups-and-menus-windows-words = outline ink line edge frame stroke border panel dock popup menu window softcore retro
find-light-on-the-panels = Light on the panels
find-how-pop-ups-open = How pop-ups open
find-light-on-the-panels-words = glow pointer hover light tracking sweep shine bar panel eye candy effect
find-how-pop-ups-open-words = animation motion spring strength bouncy unfold blur soft focus open close popups notifications launcher quick settings calendar
find-style-modern-or-retro = Style: modern or retro
find-style-modern-or-retro-words = look retro modern sticker ink outline shadow tag website classic flat calm loud quiet strong border
find-cursor-theme-and-size = Cursor theme and size
find-icons-drawn-in-your-colors = Icons drawn in your colors
find-icons-drawn-in-your-colors-words = icons tiles shape squircle circle finish glass ink ring folders files colors wallpaper accent theme dynamic
find-cursor-theme-and-size-words = pointer mouse arrow hand theme size bigger smaller retro modern glass xcursor
find-colors-from-the-wallpaper = Colors from the wallpaper
find-colors-from-the-wallpaper-words = matugen colours dynamic material you scheme generate
find-color-scheme-dark-or-light = Color scheme: dark or light
find-color-scheme-dark-or-light-words = matugen colours mode theme
find-color-scheme-style = Color scheme style
find-color-scheme-style-words = matugen tonal spot vibrant expressive monochrome rainbow fidelity neutral content fruit salad
find-wallpaper-per-screen = Wallpaper per screen
find-wallpaper-per-screen-words = monitor output display each different own picture multi
find-wallpaper-transition = Wallpaper transition
find-wallpaper-transition-words = animation fade wipe slide grow duration change effect
find-color-contrast = Color contrast
find-color-contrast-words = matugen colours stronger softer
find-screen-the-colors-are-made-from = Screen the colors are made from
find-screen-the-colors-are-made-from-words = matugen colours primary monitor output extract source
find-add-rivet-s-colors-to-matugen = Add Rivet's colors to matugen
find-add-rivet-s-colors-to-matugen-words = template config install
find-where-the-colors-come-from = Where the colors come from
find-where-the-colors-come-from-words = wallpaper palette accent follow desktop colours matugen system source theme
find-light-or-dark = Light or dark
find-light-or-dark-words = theme mode dark light system appearance style
find-accent-color = Accent color
find-accent-color-words = colour highlight tint
find-color-palette = Color palette
find-color-palette-words = colours scheme theme preset built-in nord dracula gruvbox catppuccin solarized tokyo night one dark without matugen
find-surface-color = Surface color
find-surface-color-words = background colour surface black slate navy paper custom own tint base
find-icon-theme = Icon theme
find-icon-theme-words = icons apps tray papirus adwaita breeze system installed set
find-terminals-and-editors-in-the-theme-s-colors = Terminals and editors in the theme's colors
find-terminals-and-editors-in-the-theme-s-colors-words = applications apps kitty ghostty alacritty foot zed btop terminal editor colour scheme match wallpaper
find-discord-and-btop-in-the-theme-s-colors = Discord and btop in the theme's colors
find-discord-and-btop-in-the-theme-s-colors-words = applications apps discord betterdiscord vencord vesktop equibop btop chat system monitor colour scheme match wallpaper
find-apps-built-with-qt-in-the-theme-s-colors = Apps built with Qt in the theme's colors
find-apps-built-with-qt-in-the-theme-s-colors-words = applications apps qt qt6ct qt5ct kde vlc keepassxc colour scheme match wallpaper
find-browsers-in-the-theme-s-color = Browsers in the theme's color
find-browsers-in-the-theme-s-color-words = applications apps chromium chrome brave edge helium web browser theme colour match wallpaper
find-secondary-and-tertiary-colors = Secondary and tertiary colors
find-secondary-and-tertiary-colors-words = other colourful colorful palette how much accent only some a lot
find-font = Font
find-font-words = typeface family text lettering
find-text-size = Text size
find-text-size-words = font scale bigger smaller large small zoom
find-panel-and-dock-look = Panel and dock look
find-panel-and-dock-look-words = corners radius rounded opacity transparency outline border
find-panel-popups-float-or-attach = Panel popups float or attach
find-panel-popups-float-or-attach-words = popup widget float floating attached adhere joined drawer calendar quick settings menu
find-panel-and-dock-colors = Panel and dock colors
find-panel-and-dock-colors-words = background tint primary secondary tertiary highlight colour
find-panels = Panels
find-panels-words = bar top bottom taskbar status
find-softcore = Softcore
find-softcore-words = compositor window manager windows tiling scrolling columns settings
find-key-bindings = Key bindings
find-key-bindings-words = softcore keyboard shortcuts hotkeys keys bind spawn mod super
find-keyboard-layout-and-key-repeat = Keyboard layout and key repeat
find-keyboard-layout-and-key-repeat-words = softcore xkb language variant options repeat delay rate
find-touchpad-tap-to-click-and-natural-scrolling = Touchpad: tap to click and natural scrolling
find-touchpad-tap-to-click-and-natural-scrolling-words = softcore pointer mouse trackpad cursor size theme
find-columns-and-the-overview = Columns and the overview
find-columns-and-the-overview-words = softcore column widths scroll vertical horizontal tabs scratchpad
find-blur-and-animations = Blur and animations
find-blur-and-animations-words = softcore motion speed see-through transparent shadow
find-displays = Displays
find-displays-words = screens monitors outputs arrangement position
find-resolution-and-refresh-rate = Resolution and refresh rate
find-resolution-and-refresh-rate-words = display monitor mode hz hertz size
find-display-scale = Display scale
find-display-scale-words = monitor scaling hidpi fractional zoom percent
find-rotate-a-screen = Rotate a screen
find-rotate-a-screen-words = display monitor rotation portrait turn vrr variable refresh
find-hdr-and-color-profile = HDR and color profile
find-hdr-and-color-profile-words = high dynamic range sdr white brightness nits icc icm calibration softcore
find-turn-screens-off = Turn screens off
find-turn-screens-off-words = blank monitor sleep power dpms now
find-panel-position = Panel position
find-panel-position-words = edge top bottom left right side vertical move
find-panel-offset-and-room-before-windows = Panel offset and room before windows
find-panel-offset-and-room-before-windows-words = margin distance from the screen edge reserved space gap exclusive zone
find-spacer = Spacer
find-spacer-words = panel item gap empty room space between items
find-panel-length = Panel length
find-panel-length-words = percent width height short narrow part of the screen placed start center end
find-hide-the-panel = Hide the panel
find-hide-the-panel-words = auto-hide smart hide slide away panel hiding
find-panel-shape-floating-edge-to-edge-or-islands = Panel shape: floating, edge to edge or islands
find-panel-shape-floating-edge-to-edge-or-islands-words = panel shape style rounded margin full width islands pills
find-panel-screen = Panel screen
find-panel-screen-words = monitor output display every screen
find-add-or-remove-a-panel = Add or remove a panel
find-add-or-remove-a-panel-words = new duplicate second panel
find-sub-panels = Sub panels
find-sub-panels-words = sub panel drawer shelf extra hidden panel roll out reveal stay open attach key binding
find-panel-items = Panel items
find-panel-items-words = zones left center centre right drag reorder widgets add launcher network bluetooth media notifications power
find-launcher-icon = Launcher icon
find-launcher-icon-words = apps menu start button symbol logo distro distributor grid custom picture image
find-clock-format = Clock format
find-clock-format-words = time date 24 hour 12 hour am pm strftime custom seconds
find-workspace-indicator = Workspace indicator
find-workspace-indicator-words = style look pills dots numbers names hide empty scroll switch
find-ai-usage = AI usage
find-ai-usage-words = claude codex grok openrouter deepseek limits quota usage pin keys
find-weather-in-the-panel = Weather in the panel
find-weather-in-the-panel-words = forecast temperature place city town location celsius fahrenheit units rain
find-volume-in-the-panel = Volume in the panel
find-volume-in-the-panel-words = sound audio speaker icon percent scroll mute
find-brightness-in-the-panel = Brightness in the panel
find-brightness-in-the-panel-words = screen backlight icon percent scroll
find-battery-in-the-panel = Battery in the panel
find-battery-in-the-panel-words = power charge icon percent hide charged full
find-power-menu-layout = Power menu layout
find-power-menu-layout-words = style shut down shutdown restart reboot log out lock suspend menu dialog row confirm ask countdown
find-dock-in-the-panel = Dock in the panel
find-dock-in-the-panel-words = pinned apps taskbar launcher favorites favourites open running panel item
find-system-tray = System tray
find-system-tray-words = status icons notifier appindicator tray recolor recolour monochrome passive idle
find-show-the-dock = Show the dock
find-show-the-dock-words = dock enable disable taskbar
find-dock-icon-size = Dock icon size
find-dock-icon-size-words = bigger smaller scale
find-hide-the-dock = Hide the dock
find-hide-the-dock-words = auto-hide autohide smart hide
find-keep-windows-clear-of-the-dock = Keep windows clear of the dock
find-keep-windows-clear-of-the-dock-words = reserve space exclusive zone overlap
find-dots-under-running-apps = Dots under running apps
find-dots-under-running-apps-words = indicator open windows
find-show-open-apps-in-the-dock = Show open apps in the dock
find-show-open-apps-in-the-dock-words = running unpinned windows
find-dock-look = Dock look
find-dock-look-words = corners radius opacity background tint highlight outline colour primary secondary tertiary
find-pinned-apps = Pinned apps
find-pinned-apps-words = favourites favorites add remove reorder pin unpin
find-hidden-apps = Hidden apps
find-hidden-apps-words = hide show remove visible launcher
find-launcher-as-a-grid-or-a-list = Launcher as a grid or a list
find-launcher-as-a-grid-or-a-list-words = apps menu view rows icons tiles
find-launcher-in-the-middle-or-from-the-panel = Launcher in the middle or from the panel
find-launcher-in-the-middle-or-from-the-panel-words = center centre attach affix panel position place where opens
find-quick-settings-symbol = Quick settings symbol
find-quick-settings-symbol-words = icon sliders switches toggles tiles gear control center
find-launcher-font = Launcher font
find-launcher-font-words = typeface family text lettering own
find-launcher-size = Launcher size
find-launcher-size-words = small medium large width height bigger
find-launcher-icon-size = Launcher icon size
find-launcher-icon-size-words = apps icons bigger smaller
find-answer-sums-in-the-launcher = Answer sums in the launcher
find-answer-sums-in-the-launcher-words = calculator calc math
find-find-files-from-the-launcher = Find files from the launcher
find-find-files-from-the-launcher-words = search documents contents text inside pdf index folders exclude rebuild
find-dim-the-screen-behind-the-launcher = Dim the screen behind the launcher
find-dim-the-screen-behind-the-launcher-words = darken overlay background
find-open-the-launcher-with-a-key = Open the launcher with a key
find-open-the-launcher-with-a-key-words = bind shortcut hotkey msg
find-plugins = Plugins
find-plugins-words = extensions addons add-ons third-party official panel item install enable
find-hooks = Hooks
find-hooks-words = run a command script event on lock unlock idle wallpaper notification workspace media
find-edit-the-desktop-s-widgets = Edit the desktop's widgets
find-edit-the-desktop-s-widgets-words = widget clock date move resize place add remove display monitor
find-hud = HUD
find-hud-words = dashboard hub hot corner key apps grid calendar events music
find-open-the-hud-from-a-corner = Open the HUD from a corner
find-open-the-hud-from-a-corner-words = hot corner top left right bottom
find-lock-screen-layout = Lock screen layout
find-lock-screen-layout-words = lock screen layout widgets sidebar sticker poster desk modern retro style look
find-what-the-lock-screen-shows = What the lock screen shows
find-what-the-lock-screen-shows-words = lock screen date picture avatar name battery music media playing player controls
find-lock-screen-wallpaper = Lock screen wallpaper
find-lock-screen-wallpaper-words = lock screen wallpaper blur darken dim background
find-lock-screen-message = Lock screen message
find-lock-screen-message-words = lock screen login message note text line lost found contact owner
find-lock-screen-buttons = Lock screen buttons
find-lock-screen-buttons-words = lock screen suspend restart shut down power buttons
find-ask-for-the-password-for-administrator-rights = Ask for the password for administrator rights
find-ask-for-the-password-for-administrator-rights-words = polkit authentication agent prompt pkexec sudo root admin authorize
find-widgets-side = Widgets side
find-widgets-side-words = left right
find-your-picture = Your picture
find-your-picture-words = avatar face photo profile system user account name lock login
find-weather-place-and-units = Weather place and units
find-weather-place-and-units-words = city town location celsius fahrenheit forecast
find-online-accounts = Online Accounts
find-online-accounts-words = accounts google gmail microsoft outlook icloud yahoo fastmail aol sign in app password mail calendar contacts
find-your-own-google-or-microsoft-app = Your own Google or Microsoft app
find-your-own-google-or-microsoft-app-words = client id secret oauth own app sign in
find-burrow-bubble = Burrow Bubble
find-burrow-bubble-words = server cloud sync pair pairing code self-hosted forget disconnect devices
find-import-export = Import / Export
find-import-export-words = profiles profile backup back up export import restore undo save setup copy another computer burrow bubble
find-notifications = Notifications
find-notifications-words = popups toasts cards history mako dunst corner position place width timeout duration seconds how many
find-screenshots = Screenshots
find-screenshots-words = screenshot capture edit image mark up annotate crop snip satty swappy after
find-notification-look = Notification look
find-notification-look-words = cards corners radius opacity color background outline border style
find-volume-and-brightness-pop-up = Volume and brightness pop-up
find-volume-and-brightness-pop-up-words = osd on-screen display indicator popup position place top middle bottom size color primary secondary tertiary duration caps num lock
find-night-light = Night light
find-night-light-words = warmth kelvin temperature blue light schedule sunset sunrise
find-default-apps = Default apps
find-default-apps-words = applications open with file types associations mimeapps defaults choose
find-default-web-browser = Default web browser
find-default-web-browser-words = browser internet web links http firefox chrome
find-default-email-app = Default email app
find-default-email-app-words = mail mailto client thunderbird
find-default-file-manager = Default file manager
find-default-file-manager-words = files folders directory browse
find-default-terminal = Default terminal
find-default-terminal-words = terminal emulator console shell open in terminal xdg-terminal-exec
find-default-text-editor = Default text editor
find-default-text-editor-words = editor text code plain source
find-default-music-and-video-players = Default music and video players
find-default-music-and-video-players-words = audio media player video movie songs
find-default-picture-viewer = Default picture viewer
find-default-picture-viewer-words = image photo pictures viewer
find-default-pdf-and-document-reader = Default PDF and document reader
find-default-pdf-and-document-reader-words = pdf documents reader comics epub
find-default-archive-manager = Default archive manager
find-default-archive-manager-words = zip tar archives compress extract
find-default-calendar = Default calendar
find-default-calendar-words = ics calendar events webcal
find-clipboard-history = Clipboard history
find-clipboard-history-words = copy paste copies clipboard manager history pin remember keep restart save passwords
find-keyboard-shortcuts = Keyboard shortcuts
find-keyboard-shortcuts-words = keys bind hotkeys commands msg launcher
find-window-gaps-borders-and-corners = Window gaps, borders and corners
find-window-gaps-borders-and-corners-words = gaps border corners rounded shadows unfocused opacity snug comfy roomy windows compositor niri hyprland sway mango
find-panel-size-compact-regular-or-roomy = Panel size: compact, regular or roomy
find-panel-size-compact-regular-or-roomy-words = height thickness width spacing between items compact roomy small big
find-animations-off-smooth-or-snappy = Animations: off, smooth or snappy
find-animations-off-smooth-or-snappy-words = softcore motion speed fast slow snappy smooth off
find-when-the-screen-dims-locks-and-sleeps = When the screen dims, locks and sleeps
find-when-the-screen-dims-locks-and-sleeps-words = idle timing dim lock suspend screens off battery saver balanced relaxed minutes
find-about-rivet-shell = About Rivet Shell
find-about-rivet-shell-words = version license
search-no-settings-match = No settings match
search-results = { $count ->
        [one] 1 result
       *[other] { $count } results
    }
search-in-advanced = { $place }, in Advanced
ipc-not-running = Rivet Shell isn't running in this session

## The command line

# `rivet-shell --help` in a terminal: the first line. Command names, options and file names in these stay as they are.
cli-help-about = Rivet Shell: a panel, dock, launcher, widgets and wallpaper for Wayland desktops
# Heading over the list of commands.
cli-help-usage = Usage:
# What each command does, shown in a column beside it. Keep lines about this short; break them where you like.
# A line can't start with a dot, so `{ ".tar.gz" }` writes one.
cli-help-start = Start the shell in this Wayland session
cli-help-settings = The settings window
cli-help-colors = Make the desktop's colors from a picture with matugen
cli-help-palette =
    Use a built-in palette for the colors instead (no name:
    list them)
cli-help-plugin =
    Plugins from other people: the ones installed, the ones
    shared, and adding or removing one. install also takes a
    { ".tar.gz" }, a plugin's folder or an address
cli-help-ai = AI plan usage, as the panel's AI item reads it
cli-help-lock =
    Lock the screen (the shell does this itself when idle
    and before sleep); --preview shows it without locking
cli-help-greeter =
    The login screen for greetd: runs rivet-greeter with the
    same words when it's installed, else shows it from here;
    sudo rivet-shell greeter --setup makes its shared folder
# The words after "shell:" are commands, typed as they are: translate only the explanations in parentheses and around them.
cli-help-msg =
    Tell the running shell: launcher, control-center, calendar,
    power, network, bluetooth, battery, ai, weather, sound, media, overview,
    clipboard (each opens or closes it); clipboard N (copies
    the Nth copy in its list again), clipboard clear; volume up|down|mute|N,
    mic mute, brightness up|down|N, media play-pause|next|previous|raise,
    dnd, night-light, keep-awake (each turns it on or off);
    osk (shows or hides the on-screen keyboard; add show or hide);
    subpanel NAME (opens or closes that sub panel; add open,
    close or stay); lock, unlock, settings,
    wallpaper PATH|random|next|previous, reload, quit
cli-help-desktop-entry = Add Rivet Shell Settings to the app launcher (for this user)
cli-help-service =
    Start the shell with your session as a systemd service
    (for this user); --remove-service takes it out again
cli-help-help = This help
cli-help-version = The version
# The closing paragraph. $niri, $lua, $conf and $sway are lines of compositor settings.
cli-help-after =
    Start it from your compositor (niri: { $niri }; Hyprland 0.57 and
    later, in hyprland.lua: { $lua };
    Hyprland before 0.57, in hyprland.conf: { $conf }; Sway: { $sway }), or as a service with --install-service where the
    compositor starts systemd's graphical session (niri-session, uwsm). Bind a key to
    `rivet-shell msg launcher`, and one to `rivet-shell msg hud` for the HUD. It works on niri,
    Hyprland, Sway, river, labwc, Wayfire and COSMIC, not GNOME, and needs matugen for colors
    from the wallpaper.
# `rivet-shell msg` with nothing after it. $commands is a list of command names.
cli-msg-what = msg what? ({ $commands })
# A word after rivet-shell that isn't a command.
cli-unknown-command = unknown command { $command } (see --help)

# The overview, the wallpaper item and the Desktop page.
item-wallpaper = Wallpaper
item-wallpaper-about = Click for the wallpaper's pictures.
access-overview = Overview
overview-home = Home
overview-media = Media
overview-customize = Customize
overview-done = Done
overview-add = Add to the dashboard
overview-remove = Remove
overview-move-earlier = Move earlier
overview-move-later = Move later
overview-make-wide = Make wide
overview-make-narrow = Make narrow
overview-nothing-here-yet = Nothing here yet. Choose Customize to add something.
overview-turned-off-in-plugins = Turned off in Plugins
wall-pop-wallpaper-settings = Wallpaper settings
wall-pop-previous-picture = Previous picture
wall-pop-random-picture = Random picture
wall-pop-next-picture = Next picture
settings-desktop = Desktop
set-nav-the-overview-and-the-hud = The overview and the HUD
settings-open-the-overview-from-the-clock = Open the overview from the clock
settings-customize-the-overview = Customize the Overview
settings-reset-the-overview = Reset the Overview
settings-open-the-overview = Open the overview
set-item-opts-open-the-overview-when-clicked = Open the overview when clicked
section-overview = Overview
section-overview-tabs = Overview tabs
find-overview = Overview
find-overview-words = dashboard clock click tabs media calendar quick settings weather wallpaper
find-overview-tabs = Overview tabs
find-overview-tabs-words = order show hide media calendar quick settings weather wallpaper

# Appearance > Title bars: how every Rivet title bar looks. "Match style" keeps what the chosen style (Modern, Retro, Glass) has.
section-title-bars = Title bars
settings-title-bars-look = Button look
settings-title-bars-side = Button side
settings-title-bars-buttons = Buttons
settings-title-bars-title = Title
settings-title-bars-height = Height
settings-title-bars-icon = App icon
settings-title-bars-unfocused = Other windows
settings-title-bars-match = Match style
settings-title-bars-match-is = Match style ({ $name })
settings-title-bars-show = Show
settings-title-bars-hide = Hide
settings-title-bars-sample-focused = Focused window
settings-title-bars-sample-other = Another window
settings-title-bars-toolkits = GTK and KDE apps use the button side and buttons you choose here.
find-title-bars = Title bars
find-title-bars-words = decorations window buttons close minimize maximize traffic lights left right side height app icon unfocused gtk kde frame

# Softcore's settings on the Shell's topical cards, each with Softcore's mark (its tooltip below), shown only under Softcore.
section-windows = Windows
section-keyboard-and-touchpad = Keyboard and touchpad
set-softcore-page-a-softcore-setting = A Softcore setting. Click to see it on the Softcore page.
# What a screen reader calls Softcore's mark beside a setting. $setting is the setting's name.
set-softcore-page-see-setting = See { $setting } on the Softcore page

## What rivet-shell prints on the command line
# $error is the system's own message, in English.
cli-no-own-path = couldn't find this program: { $error }
# $path is a file.
cli-couldnt-write = couldn't write { $path }: { $error }
cli-couldnt-remove = couldn't remove { $path }: { $error }
cli-no-systemctl = systemctl isn't installed, so there's no service to set up here
# $args is what was passed to the command, kept as typed.
cli-systemctl-failed = systemctl --user { $args } failed: { $error }
cli-service-not-installed = the service isn't installed for this user
# A file was written.
cli-added = Added { $path }
# A file was deleted, or a plugin ($path is then its name).
cli-removed = Removed { $path }
# After the service is installed. $command is typed as it is.
cli-service-added = Rivet Shell now starts with your session. Take its line out of your compositor's settings, then log in again or run: { $command }
# After the service is removed.
cli-service-removed = Start Rivet Shell from your compositor's settings from now on.
cli-settings-window-failed = couldn't open the settings window: { $error }
# $path is a picture.
cli-colors-made = Colors made from { $path }
# $name is what was typed. 'rivet-shell palette' is a command.
cli-no-palette = no palette named "{ $name }" (rivet-shell palette lists them)
# 'rivet-shell msg quit' is a command.
cli-already-running = already running in this session (rivet-shell msg quit stops it)
# The words in the brackets are commands: keep them.
cli-plugin-what = plugin what? (list, available, install NAME, remove NAME)
# A column of 'plugin list': who the plugin is from.
cli-plugin-official = official
# The same column.
cli-plugin-third-party = third-party
# The same column, for a plugin that needs an app. $from is one of the two above.
cli-plugin-needs = { $from }, needs { $app }
# The last column: the plugin is on.
cli-plugin-on = on
# The last column: the plugin is off.
cli-plugin-off = off
# The last column, for a plugin the plugin list turned off. $why comes from the list.
cli-plugin-revoked = revoked: { $why }
# After a line of 'plugin available'.
cli-plugin-needs-mark = (needs { $app })
# After a line of 'plugin available'.
cli-plugin-installed-mark = (installed)
cli-plugin-none-shared = No plugins are shared yet.
# 'rivet-shell plugin available' is a command.
cli-plugin-unknown = no plugin called { $name } is shared (see rivet-shell plugin available)
# $folder is where it was put.
cli-plugin-installed = Installed { $name } in { $folder }.
# Follows cli-plugin-installed when the plugin is off. Settings and Plugins are the window's page names.
cli-plugin-turn-on = Turn it on in Settings, Plugins.
# $path is the rivet-greeter program.
cli-greeter-fallback = Couldn't start { $path } ({ $error }), so the login screen runs from Rivet Shell.
# $word is what was typed; --setup is typed as it is.
cli-greeter-unknown = rivet-shell greeter doesn't know { $word }. Run it with no words for the login screen, or with --setup.
cli-greeter-no-folder = Couldn't make { $path } ({ $error }). Run this with sudo.
cli-greeter-made = Made { $path }. Each person's Rivet Shell now leaves its wallpaper and look there.
# Followed by the lines to put in the file.
cli-greeter-config = To use the login screen, set greetd's default session in { $file }:
# After the lines.
cli-greeter-after = Then change your wallpaper (or restart Rivet Shell) so it leaves yours, and restart greetd.

## Passwords page (Rivet Lockbox)

# Card title.
section-saved-passwords = Saved passwords
# Card title.
section-keyring = Keyring
# Search result.
find-saved-passwords = Saved passwords
# Other words search matches.
find-saved-passwords-words = keyring secrets lockbox copy delete search unlock wallet
# Search result.
find-keyring-password = Keyring password
# Other words search matches.
find-keyring-password-words = change password lock now screen locks sleep suspend lockbox
set-passwords-reading = Reading your saved passwords…
set-passwords-the-keyring-isnt-running = Couldn't reach Rivet Lockbox.
# { $other } is the other keyring program's name, such as gnome-keyring-daemon.
set-passwords-other-keyring-answers = { $other } answers for saved passwords now, so apps don't save new ones here.
set-passwords-import-passwords = Import Passwords
# { $other } is the other keyring program's name.
set-passwords-importing = Importing… { $other } may ask for its password in its own window.
set-passwords-imported-counts = Imported: { $added }. Already here: { $here }.
set-passwords-search = Search passwords
set-passwords-none-yet = No saved passwords yet. They show up here when an app saves one.
set-passwords-locked = Locked
set-passwords-unlock = Unlock
# A saved password with no name.
set-passwords-untitled = Untitled
set-passwords-copy = Copy
set-passwords-delete = Delete
set-passwords-copy-password = Copy Password
set-passwords-keep = Keep
set-passwords-it-leaves-the-clipboard-after-30-seconds = It leaves the clipboard after 30 seconds.
set-passwords-apps-will-ask-for-it-again = The app that saved it will ask for it again.
set-passwords-copied-cleared-in-30-seconds = Copied. It leaves the clipboard in 30 seconds.
# { $date } is a date.
set-passwords-changed-date = Changed { $date }
set-passwords-that-didnt-work = That didn't work. Try again.
set-passwords-change-password = Change Password
set-passwords-lock-now = Lock Now
set-passwords-lock-when-the-screen-locks = Lock when the screen locks
set-passwords-lock-before-the-computer-sleeps = Lock before the computer sleeps

## Printers

# Error. $program is a command's name, like lpadmin.
printers-program-is-missing = { $program } isn't installed
printers-took-too-long = The printing system took too long to answer
printers-it-didnt-work = It didn't work
# Shown when the printing system is on another computer.
printers-the-server-refused = The print server refused: your account there needs administrator rights
printers-needs-an-administrator-without-pkexec = This needs an administrator, and pkexec isn't installed
# Error, after the password window was closed or the password refused.
printers-needs-an-administrators-password = This needs an administrator's password
printers-no-driver-for-it = No driver for this printer is installed
# Sample printer name in screenshots.
printers-demo-office = Office Laser
# Sample printer location (a room at home) in screenshots.
printers-demo-study = Study
# Sample printer name in screenshots.
printers-demo-photo = Photo Inkjet

## Settings: printers

# A printer's state.
set-printers-ready = Ready
# A printer's or a job's state.
set-printers-printing = Printing
# A printer's or a job's state.
set-printers-paused = Paused
# A printer's state: it can't be reached.
set-printers-offline = Offline
# A printer's state.
set-printers-out-of-paper = Out of paper
# A printer's state: a jam, an open cover, no toner.
set-printers-needs-attention = Needs attention
# Marks the default printer.
set-printers-default = Default
# A job's state: not started yet.
set-printers-waiting = Waiting
# Button.
set-printers-set-as-default = Set as Default
# Button.
set-printers-pause-printer = Pause Printer
# Button.
set-printers-resume-printer = Resume Printer
# Button.
set-printers-print-test-page = Print Test Page
# Button, opens CUPS' web page.
set-printers-advanced-settings = Advanced Settings
# Tooltip on Advanced Settings.
set-printers-opens-cups-in-the-browser = Opens CUPS' web page in your browser.
# Button.
set-printers-remove = Remove
# Question before removing. $name is the printer's name.
set-printers-remove-this-printer = Remove { $name }?
# Button: don't remove the printer.
set-printers-keep-it = Keep It
# Heading over a printer's waiting jobs.
set-printers-queue = Queue
# Button.
set-printers-cancel-job = Cancel Job
# Button.
set-printers-pause-job = Pause Job
# Button.
set-printers-resume-job = Resume Job
set-printers-reading = Reading printers…
set-printers-printing-needs-cups = CUPS, which handles printing, isn't installed
set-printers-install-the-cups-package = Install the cups package to add printers.
set-printers-cups-isnt-running = CUPS, which handles printing, isn't running
set-printers-install-cups-then-start-it = Install the cups package if it's missing, then start it.
set-printers-advanced-has-the-command = Switch to Advanced for the command that starts it.
# Label beside the command that starts CUPS.
set-printers-start-cups = Start CUPS
set-printers-no-printers-yet = No printers yet. Add one below.
# Button.
set-printers-find-printers = Find Printers
# Button while searching.
set-printers-looking = Looking…
# Button.
set-printers-find-as-administrator = Find as Administrator
set-printers-finding-printers-needs-an-administrator = Looking for printers needs an administrator's password here.
set-printers-no-new-printers-found = No new printers found.
# Button.
set-printers-add = Add
# Text field.
set-printers-address = Printer address
# Hint under the address field.
set-printers-a-host-name-or-a-device-address = A name like printer.local, or a full address like ipp://printer.local/ipp/print.
set-printers-adding = Adding the printer…

## Settings: printers, in the sidebar and search

# Page name.
settings-printers = Printers
# Line under the page's title.
set-nav-printers-their-queues-and-adding-one = Your printers, their queues, and adding new ones
# Card title.
section-printers = Printers
# Card title.
section-add-a-printer = Add a printer
# Search result.
find-printers = Printers
# Other words search matches.
find-printers-words = print printing cups queue job paused offline paper default test page remove
# Search result.
find-add-a-printer = Add a printer
# Other words search matches.
find-add-a-printer-words = find network usb wifi ipp airprint install new

## Accessibility page
settings-accessibility = Accessibility
set-nav-contrast-text-size-and-motion = Contrast, text size and motion
section-seeing = Seeing
section-motion = Motion
set-access-high-contrast = High contrast
set-access-high-contrast-hint = Plain backgrounds, full-strength text and an edge on every control.
set-access-text-size = Text size
set-access-text-size-hint = Makes text bigger in Rivetsoft's apps, on top of each app's own size.
set-access-reduce-motion = Reduce motion
set-access-reduce-motion-hint = Panels, pop-ups and windows appear and go at once instead of sliding, fading or bouncing.
find-high-contrast = High contrast
find-high-contrast-words = accessibility a11y contrast vision low sight readable outline black white strong
find-larger-text = Larger text
find-larger-text-words = accessibility a11y text size font scale bigger large print zoom vision every app
find-reduce-motion = Reduce motion
find-reduce-motion-words = accessibility a11y animations animation motion sickness still stop slide fade bounce spring
section-zoom = Zoom
section-typing = Typing
set-access-zoom-keys = Super+Alt+8 turns it on or off; Super+Alt+= and Super+Alt+- zoom in and out.

## The Start Menu, and plugins' own popups

plugin-start-menu-name = Start Menu
plugin-start-menu-description = Your apps, pins, recent files and power buttons in one menu
start-menu-start = Start
start-menu-search-hint = Search apps and files
start-menu-pinned = Pinned
start-menu-all-apps = All Apps
start-menu-pins-go-here = Pinned apps go here. Right-click an app to pin it.
start-menu-recent = Recent
start-menu-recent-files-show-up-here = Files you open show up here.
start-menu-back = Back
start-menu-by-category = Categories
start-menu-a-to-z = A to Z
start-menu-pin-to-start = Pin to Start
start-menu-unpin-from-start = Unpin from Start
view-type-to-search = Type to search
view-apps = Apps
view-other-results = Other results
view-drag-or-ctrl-arrows-to-move = Drag it, or press Ctrl and an arrow key, to move it
view-category-accessories = Accessories
view-category-development = Development
view-category-education = Education
view-category-games = Games
view-category-graphics = Graphics
view-category-internet = Internet
view-category-office = Office
view-category-science = Science
view-category-sound-and-video = Sound and Video
view-category-settings = Settings
view-category-system = System
view-category-other = Other
set-plugins-needs-a-newer-rivet-shell = Needs a newer Rivet Shell
plugin-slot-from = { $label } ({ $plugin })
set-plugins-asks-for = Asks for: { $list }
set-plugins-permission-apps = your apps
set-plugins-permission-launch = opening apps and files
set-plugins-permission-pins = the dock's pinned apps
set-plugins-permission-recent = recent files
set-plugins-permission-user = your name and picture
set-plugins-permission-power = locking and the power buttons
set-plugins-permission-keys = the Super key
osk-name = On-screen keyboard
osk-keys = Keys
osk-shift = Shift
osk-ctrl = Ctrl
osk-caps = Caps
osk-caps-lock = Caps Lock
osk-escape = Escape
osk-backspace = Backspace
osk-tab = Tab
osk-enter = Enter
osk-space = Space
osk-left = Left
osk-right = Right
osk-up = Up
osk-down = Down
osk-home = Home
osk-end = End
osk-page-up = Page Up
osk-page-down = Page Down
osk-insert = Insert
osk-delete = Delete
osk-page-up-short = PgUp
osk-page-down-short = PgDn
osk-insert-short = Ins
osk-delete-short = Del
osk-letters = Letters
osk-symbols = Symbols
osk-smaller = Smaller keys
osk-larger = Larger keys
osk-dock = Dock along the bottom
osk-float = Float
osk-hide = Hide keyboard
osk-move = Move keyboard
osk-no-typing = This desktop doesn't accept typing from an on-screen keyboard.
osk-no-layout = Couldn't read the keyboard layout, so the on-screen keyboard has no keys to show.
bar-on-screen-keyboard = On-screen keyboard
item-keyboard = Keyboard
item-keyboard-about = Shows or hides the on-screen keyboard.
section-on-screen-keyboard = On-screen keyboard
find-on-screen-keyboard = On-screen keyboard
find-on-screen-keyboard-words = accessibility a11y osk virtual keyboard touch type click keys pointer mouse dwell hover sticky
set-access-osk = On-screen keyboard
set-access-osk-hint = Type by clicking keys on the screen. Add the Keyboard item on the Panels page to show and hide it.
set-access-osk-auto = Show when a text field is ready for typing
set-access-osk-float = Float instead of docking along the bottom
set-access-osk-size = Key size
set-access-osk-dwell = Type by resting the pointer on a key
set-access-osk-dwell-hint = For typing without pressing a button.
set-access-osk-dwell-time = Rest for
set-access-osk-seconds = { $seconds } s
item-input-source = Input Source
item-input-source-about = The input method or keyboard layout in use. Click to switch.
section-input-methods = Input methods
find-input-methods = Input methods
find-input-methods-words = ime fcitx5 ibus chinese japanese korean pinyin mozc hangul cjk language keyboard typing xmodifiers
set-input-none = Install fcitx5 or IBus to type Chinese, Japanese or Korean.
set-input-running = { $name } is running
set-input-not-running = { $name } is installed but not running
set-input-start = Start { $name } with the session
set-input-start-hint = It starts when you log in, and X11 apps can use it too.
set-input-configure = Configure…

## The desktop portal's questions (src/portal)
portal-allow = Allow
portal-deny = Deny
portal-open = Open
portal-open-file = Open “{ $file }”
portal-open-link = Open link
portal-open-with = Open with
portal-choose-app = Choose an app to open it with.
portal-no-apps = No installed app can open this. Install one that can, then try again.
portal-share = Share
portal-share-details = Share your name and picture with { $app }?
portal-share-details-unnamed = Share your name and picture with this app?
portal-share-details-line = It can show who you are, and won't see your password.
portal-add = Add
portal-add-launcher = Add “{ $name }” to your apps?
portal-launcher-web = A web app for { $target }.
portal-launcher-app = { $app } is adding it to the launcher.
portal-launcher-unnamed = An app is adding it to the launcher.
portal-launcher-name = Name
portal-print = Print
portal-print-title = Print
portal-print-named = Print “{ $title }”
portal-print-no-printers = No printers yet. Add one on Settings' Printers page.
portal-print-printer = Printer
portal-print-copies = Copies
portal-print-pages = Pages
portal-print-all = All
portal-print-some = Some
portal-print-paper = Paper
portal-print-orientation = Orientation
portal-print-portrait = Portrait
portal-print-landscape = Landscape
portal-print-color = Color
portal-print-in-color = Color
portal-print-black-and-white = Black and White
portal-print-two-sided = Two-sided
portal-print-one-sided = Off
portal-print-long-edge = Long Edge
portal-print-short-edge = Short Edge
settings-privacy = Privacy
set-nav-what-apps-may-do-and-the-apps-they-added = What apps may do, and the apps they added
section-app-permissions = App permissions
section-added-apps = Added apps
find-app-permissions = App permissions
find-app-permissions-words = privacy portal flatpak sandbox allow deny screenshot wallpaper camera microphone location background ask again reset
find-added-apps = Added apps
find-added-apps-words = web app launcher shortcut portal browser install remove
find-notifications-from-each-app = Notifications from each app
find-notifications-from-each-app-words = portal flatpak app mute block allow turn off
set-privacy-screenshots = Take screenshots without asking
set-privacy-wallpaper = Set the wallpaper
set-privacy-notifications = Show notifications
set-privacy-background = Run in the background
set-privacy-location = See your location
set-privacy-camera = Use the camera
set-privacy-microphone = Use the microphone
set-privacy-speakers = Play sound
set-privacy-unsandboxed = Apps outside a sandbox
set-privacy-none-asked = No app has asked yet.
set-privacy-ask-again = Ask Again
set-privacy-ask-again-hint = Forget this answer, so the app asks next time.
set-privacy-allowed = Allowed
set-privacy-not-allowed = Not allowed
set-privacy-couldnt = Couldn't read or change app permissions: { $e }
set-privacy-no-launchers = No app has added one yet.
set-privacy-remove-launcher = Remove { $name }
set-privacy-launchers-hint = Web apps and shortcuts your browser and other apps added to the launcher.
set-privacy-no-notifying-apps = Apps that send notifications through the desktop show here.
portal-always-files = Always open this kind of file with it
portal-always-links = Always open links like this with it



## Settings: system services

sysbus-not-allowed = Not changed, because the password wasn't given.
set-search-menu-search = Search
set-search-menu-nothing-matches = Nothing matches.

## Settings: Date & Time

settings-date-time = Date & Time
set-nav-the-clock-and-time-zone = The clock and time zone
section-clock = Clock
section-time = Time
section-time-zone = Time zone
set-datetime-time = Hours
set-datetime-24-hour = 24-hour
set-datetime-12-hour = 12-hour
set-datetime-date = Date
set-datetime-no-date = No date
set-datetime-custom = Custom
set-datetime-shows-as = Shows as
set-datetime-automatic-time = Set the time automatically
set-datetime-no-time-service = No time service is installed.
set-datetime-automatic-zone = Set the time zone automatically
set-datetime-automatic-zone-about = Sends your approximate location to Open-Meteo to find the zone.
set-datetime-zone = Time zone
set-datetime-reading = Reading…
set-datetime-manual = Date and time
set-datetime-year = Year
set-datetime-month = Month
set-datetime-day = Day
set-datetime-hour = Hour
set-datetime-minute = Minute
set-datetime-set-time = Set Time
find-time-and-date-format = Time and date format
find-time-and-date-format-words = 24 hour 12 hour am pm clock panel
find-set-the-time-automatically = Set the time automatically
find-set-the-time-automatically-words = clock network ntp sync
find-time-zone = Time zone
find-time-zone-words = timezone city region location daylight saving

## Settings: Region & Language

settings-region-language = Region & Language
set-nav-language-and-formats = Your language and formats
section-language = Language
section-whole-computer = Whole computer
set-region-language = Language
set-region-formats = Formats
set-region-computers = Same as the computer
set-region-same-as-language = Same as the language
set-region-next-sign-in = Applies the next time you sign in.
set-region-installed-only = Only languages installed on this computer are listed.
set-region-not-set = Not set
set-region-use-for-everyone = Use for Everyone
set-region-everyone-about = Also used for new accounts and the login screen.
set-region-reading = Reading…
find-language = Language
find-language-words = locale translation region english german french spanish japanese chinese
find-formats = Formats
find-formats-words = locale numbers dates currency money paper units region

## Settings: your account and other users

accounts-wrong-password = The current password isn't right.
accounts-password-not-changed = The password wasn't changed.
set-user-page-name = Name
set-user-page-save = Save
section-password = Password
set-user-page-current-password = Current password
set-user-page-new-password = Password
set-user-page-change-to = New password
set-user-page-new-password-again = Password again
set-user-page-passwords-differ = The passwords don't match.
set-user-page-change-password = Change Password
set-user-page-password-changed = Password changed.
section-other-users = Other users
set-user-page-no-other-users = No other users yet.
set-user-page-administrator = Administrator
set-user-page-remove-user = Remove { $name }
set-user-page-remove-question = Remove { $name }? You can keep their files or delete them. Deleted files can't be recovered.
set-user-page-keep-files = Remove and Keep Files
set-user-page-delete-files = Remove and Delete Files
set-user-page-cancel = Cancel
set-user-page-add-user = Add User
set-user-page-username = Username
set-user-page-username-taken = That username is taken.
set-user-page-username-rule = Use lowercase letters, digits, - and _, starting with a letter.
set-user-page-add = Add
find-change-your-password = Change your password
find-change-your-password-words = login passwd sign in account
find-other-users = Other users
find-other-users-words = add remove account administrator admin people

## Settings: keyboard, mouse, touchpad, pen and touch

nav-input = Input
settings-keyboard = Keyboard
settings-mouse = Mouse
settings-touchpad = Touchpad
settings-pen-touch = Pen & Touch
set-nav-layouts-typing-and-input-methods = Layouts, typing and input methods
set-nav-pointer-buttons-and-scrolling = Pointer, buttons and scrolling
set-nav-taps-scrolling-and-gestures = Taps, scrolling and gestures
set-nav-which-screen-pens-and-touch-work-on = Which screen pens and touch work on
section-layouts = Layouts
section-special-keys = Special keys
section-pointer = Pointer
section-scrolling = Scrolling
section-clicking = Clicking
section-gestures = Gestures
section-pen-tablet = Pen tablet
section-touchscreen = Touchscreen
set-inputs-add-layout = Add layout…
set-inputs-remove-layout = Remove { $name }
set-inputs-up = Move up
set-inputs-down = Move down
set-inputs-switch-with = Switch layouts with
set-inputs-no-shortcut = No shortcut
set-inputs-both-shifts = Both Shift keys
set-inputs-per-window = Remember the layout for each window
set-inputs-repeat-delay = Delay before repeating
set-inputs-repeat-speed = Repeat speed
set-inputs-try-it = Try it
set-inputs-hold-a-key = Hold down a key
set-inputs-numlock = Num Lock on at sign-in
set-inputs-compose = Compose key
set-inputs-caps-usual = Caps Lock
set-inputs-caps-escape = Escape
set-inputs-caps-control = Ctrl
set-inputs-caps-swap = Swap with Escape
set-inputs-caps-off = Off
set-inputs-none = None
set-inputs-custom = Custom
set-inputs-right-alt = Right Alt
set-inputs-right-ctrl = Right Ctrl
set-inputs-menu-key = Menu key
set-inputs-right-super = Right Super
set-inputs-speed = Speed
set-inputs-acceleration = Acceleration
set-inputs-default = Default
set-inputs-adaptive = Adaptive
set-inputs-flat = Flat
set-inputs-primary-button = Primary button
set-inputs-left = Left
set-inputs-right = Right
set-inputs-middle-paste = Middle-click to paste
set-inputs-natural-scrolling = Natural scrolling
set-inputs-wheel-speed = Wheel speed
set-inputs-off-while-typing = Ignore while typing
set-inputs-tap-to-click = Tap to click
set-inputs-tap-and-drag = Tap and drag
set-inputs-right-click = Right-click
set-inputs-by-corner = Bottom-right corner
set-inputs-two-fingers = Two fingers
set-inputs-scroll-with = Scroll with
set-inputs-the-edge = The edge
set-inputs-gestures = Gestures
set-inputs-three-fingers = Three fingers up and down
set-inputs-workspaces = Switch workspaces
set-inputs-overview = Open the overview
set-inputs-gesture-speed = Gesture speed
set-inputs-display = Screen
set-inputs-automatic = Automatic
set-inputs-middle-click = Middle-click
set-inputs-back = Back
set-inputs-forward = Forward
set-inputs-nothing = Nothing
set-inputs-lower-button = Lower pen button
set-inputs-upper-button = Upper pen button
find-keyboard-layouts = Keyboard layouts
find-keyboard-layouts-words = language variant switch qwerty azerty dvorak colemak
find-key-repeat = Key repeat
find-key-repeat-words = delay rate speed hold num lock
find-caps-lock-and-compose-key = Caps Lock and Compose key
find-caps-lock-and-compose-key-words = escape control accents special characters
find-mouse-speed = Mouse speed
find-mouse-speed-words = pointer sensitivity acceleration left handed primary button middle click paste
find-mouse-scrolling = Mouse scrolling
find-mouse-scrolling-words = natural scroll wheel speed direction reverse
find-tap-to-click = Tap to click
find-tap-to-click-words = touchpad trackpad tap drag right click
find-touchpad-scrolling = Touchpad scrolling
find-touchpad-scrolling-words = natural two finger edge trackpad
find-touchpad-gestures = Touchpad gestures
find-touchpad-gestures-words = swipe three fingers workspaces overview trackpad
find-pen-tablet = Pen tablet
find-pen-tablet-words = drawing tablet stylus buttons screen display map
find-touchscreen = Touchscreen
find-touchscreen-words = touch screen display map
settings-startup-apps = Startup Apps
set-nav-apps-that-open-when-you-sign-in = Apps that open when you sign in
set-startup-none = Nothing opens when you sign in.
set-startup-remove = Remove { $name }
set-startup-add-app = Add an app
set-startup-add-command = Add a command
set-startup-name = Name
set-startup-command = Command
set-startup-add = Add
section-startup-apps = Startup apps
section-add = Add
find-startup-apps = Startup apps
find-startup-apps-words = autostart sign in login boot launch automatically open
find-add-a-startup-app = Add a startup app
find-add-a-startup-app-words = autostart command script run at login
settings-login-screen = Login Screen
set-nav-what-you-see-before-you-sign-in = What you see before you sign in
set-login-update = Update Rivet Greeter to change these.
set-login-set-up = Set Up
set-login-use = Use Rivet Greeter
set-login-on = Rivet Greeter is your login screen.
set-login-other = Another login screen starts with this computer.
set-login-undo = Undo the last change
set-login-follow = Use my wallpaper and colors
set-login-desktop = Desktop
set-login-last-used = The one used last
set-login-auto = Sign in automatically
set-login-auto-other = Signs in { $name } automatically
set-login-show = Show { $name }
login-not-installed = Rivet Greeter isn’t installed.
section-login-screen = Login screen
section-signing-in = Signing in
section-people = People
find-login-screen = Login screen
find-login-screen-words = greeter sign in greetd display manager
find-login-screen-wallpaper = Login screen wallpaper
find-login-screen-wallpaper-words = greeter background colors theme before login
find-automatic-login = Automatic login
find-automatic-login-words = autologin without password default session desktop
find-users-on-the-login-screen = Users on the login screen
find-users-on-the-login-screen-words = hide account list show people
set-updates-tray = Keep Rivet Manager in the tray
set-updates-tray-hint = It starts when you sign in and shows a dot when updates are ready.
set-updates-notify = Send a notification when updates are ready
set-updates-look-for = Look for updates
set-updates-only-at-sign-in = only when I sign in
set-updates-every-day = every day
set-updates-every-hours = every { $count } hours
set-updates-stable = Stable
set-updates-alpha = Alpha
set-updates-edge = Edge
set-updates-stable-hint = Apps with no stable version yet get their alpha versions.
set-updates-alpha-hint = Each app's alpha versions, as soon as they're out.
set-updates-edge-hint = Each app's newest code, built every night. It can break.
set-updates-other = { $updater } updates this system.
set-updates-open = Open { $updater }
set-updates-system-on = Update the system from Rivet Manager
set-updates-mixtape = One update covers the system's packages, the Rivetsoft desktop and Flatpak apps.
set-updates-through = Updates go through { $program }, and Flatpak apps update with them.
set-updates-needs-packagekit = Needs PackageKit, which isn't installed here.
set-updates-image = This system updates as a whole image, so Rivet Manager leaves updates to it.
set-updates-live = A live session isn't updated. System updates start once it's installed.
settings-updates = Updates
section-system-updates = System updates
section-tray = Tray
section-versions = Versions
set-updates-manager = Open Rivet Manager
set-nav-how-updates-arrive-and-which-versions-you-get = How updates arrive, and which versions you get
find-system-updates = System updates
find-system-updates-words = upgrade packages flatpak pacman rivet manager
find-update-tray-icon = Update tray icon
find-update-tray-icon-words = notification check how often rivet manager
find-update-channel = Update channel
find-update-channel-words = stable alpha edge nightly prerelease versions
cli-help-settings-updates = Open Settings on the Updates page

## AI tools

help-mcp = Serve its tools to AI assistants, on standard input and output
prefs-tools-about = What AI assistants can use, and when they ask
settings-ai-tools = AI Tools
find-ai-tools = AI Tools
find-ai-tools-words = assistant mcp claude codex chatgpt agent automation allow ask permission copy setup
tool-status = See the desktop's status
tool-status-about = See the volume, brightness, what is playing, the network, the battery, and whether Do Not Disturb, night light and keep awake are on.
tool-set_volume = Set the volume
tool-set_volume-about = Set how loud the computer is, or mute it.
tool-set_brightness = Set the brightness
tool-set_brightness-about = Set how bright the computer's own screen is.
tool-control_media = Control what is playing
tool-control_media-about = Play, pause, stop or skip in the player the panel shows.
tool-turn = Turn a quick setting on or off
tool-turn-about = Turn Do Not Disturb, night light or keep awake on or off.
tool-set_wallpaper = Change the wallpaper
tool-set_wallpaper-about = Put a picture on the desktop, and update any colors made from the wallpaper.
tool-lock_screen = Lock the screen
tool-lock_screen-about = Lock the screen, the same way the person's lock key does.

## AI tools: notifications

tool-list_notifications = Read notifications
tool-list_notifications-about = Read the notifications in the panel's list, latest first.
