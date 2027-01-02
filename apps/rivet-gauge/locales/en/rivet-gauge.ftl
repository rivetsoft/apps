### Rivet Gauge, the system monitor (apps/rivet-gauge): how busy the computer is, its processes, file systems and startup apps. English is the source.

## The command line: rivet-gauge --help. Keep the commands and FILE.png as they are.

help-title = Rivet Gauge: watch the processor, memory, disks and network, and end processes that hog them
help-usage = Usage:
help-open = Open the window
help-screenshot = Draw the window with sample data and save it
help-desktop-entry = Add Rivet Gauge to the app launcher for this user
help-mcp = Serve its tools to AI assistants, on standard input and output
help-version = Print the version
help-pages =
    The window has four pages: Processes (sort, search, end, pause or reprioritize them, as a
    list or a tree), Resources (the processor, memory, disks, network and graphics over the last
    minute), File Systems (each one's space) and Startup Apps.
# After --install-desktop-entry. $path is the launcher entry it wrote.
cli-added = Added { $path }
# After "rivet-gauge: ".
error-unknown-option = unknown option { $option }

## The window

# The sidebar's heading.
heading-this-computer = This Computer
section-processes = Processes
section-resources = Resources
section-file-systems = File Systems
section-startup = Startup Apps
menu-file = File
menu-edit = Edit
menu-view = View
menu-process = Process
menu-help = Help
# A submenu of Process: how soon the system gives the process its turn.
menu-priority = Priority
priority-very-high = Very High
priority-high = High
priority-normal = Normal
priority-low = Low
priority-very-low = Very Low
tip-show-sidebar = Show the sidebar
tip-hide-sidebar = Hide the sidebar
tip-menu = Menu
tip-end = Ask the chosen process to end
tip-tree = Show each process under the one that started it
tip-properties = The chosen process's details and open files
button-end-process = End Process

## Processes

find-a-process = Find a process
# A choice of whose processes show: this user's, or everyone's.
mine = Mine
every-users = Every user's
col-name = Name
col-cpu = CPU
col-memory = Memory
# Disk reads and writes a second.
col-disk = Disk
col-pid = PID
col-user = User
# A process that's paused.
name-paused = { $name } · Paused
# Read by a screen reader after a process's name.
row-described = { $cpu } CPU, { $memory }
no-processes = No processes to show
no-match = No process matches “{ $query }”

## Asking before ending a process. $name is its name.

ask-end = End “{ $name }”?
ask-end-yes = End Process
ask-end-line = Anything it hasn't saved may be lost.
ask-force-quit = Force quit “{ $name }”?
ask-force-quit-yes = Force Quit
ask-force-quit-line = It ends at once, without saving anything.
ask-end-tree = End “{ $name }” and its children?
ask-end-tree-yes = End Them
ask-end-tree-line = Every process it started ends too, and anything they haven't saved may be lost.

## What happened, at the bottom of the window. $name is the process's name.

done-asked-to-end = Asked { $name } to end
done-force-quit = Force quit { $name }
done-ended-tree = { $count ->
    [one] Asked { $name } to end
   *[other] Asked { $name } and { $count } processes under it to end
}
done-paused = Paused { $name }
done-continued = { $name } goes on
done-priority = Changed { $name }'s priority
problem-couldnt-reach = Couldn't reach { $name }
problem-couldnt-raise = Couldn't raise { $name }'s priority
why-another-user = It belongs to another user.
why-gone = It has already ended.
why-raise = Raising a priority takes an administrator.
problem-startup = Couldn't change { $name }

## Properties, a window about one process

props-title = { $name }
props-process = Process
props-command = Command
# The app a process belongs to.
props-app = App
props-flatpak = { $id } (Flatpak)
props-ids = Process ID
props-ids-value = { $pid }, started by { $ppid }
props-state = State
props-cpu = Processor
props-disk-value = { $read } read, { $written } written
props-threads = Threads
# Niceness: from -20 (first in line) to 19 (last).
props-nice = Niceness
props-running-for = Running for
duration-hours = { $hours } h { $minutes } min
duration-minutes = { $minutes } min
props-open = { $count ->
    [one] 1 open file
   *[other] { $count } open files
}
props-open-none = Nothing it has open can be read.
props-pipe = Pipe
state-running = Running
state-sleeping = Sleeping
state-waiting = Waiting for a disk
state-paused = Paused
state-zombie = Ended, not yet cleared away
state-idle = Idle

## Resources

card-processor = Processor
card-memory = Memory
card-disk = Disk Activity
card-network = Network
card-graphics = Graphics
card-temperatures = Temperatures
card-battery = Battery
cores = { $count ->
    [one] 1 core
   *[other] { $count } cores
}
cores-model = { $count ->
    [one] 1 core · { $model }
   *[other] { $count } cores · { $model }
}
core-tip = Core { $core }: { $share }
core-tip-mhz = Core { $core }: { $share } at { $mhz } GHz
# How many processes waited for the processor, on average, over 1, 5 and 15 minutes.
load = Load: { $one }, { $five }, { $fifteen }
size-of = { $used } of { $total }
swap-of = Swap: { $used } of { $total }
no-swap = No swap
cant-read = Can't be read here
not-known = Not known
vram-of = { $name } · { $used } of { $total } video memory
read = Read
written = Written
received = Received
sent = Sent
graph-processor = The processor over the last minute
graph-memory = Memory and swap over the last minute
graph-disk = Disk activity over the last minute
graph-network = The network over the last minute
graph-graphics = Graphics over the last minute
battery-charging = Charging
battery-charging-watts = Charging at { $watts } W
battery-using-watts = Using { $watts } W
celsius = { $n } °C
# Fan speed.
rpm = { $n } RPM
up-hours = Up for { $hours } h { $minutes } min
up-minutes = Up for { $minutes } min
percent = { $n }%
# A size a second.
per-second = { $size }/s

## File Systems

no-file-systems = No file systems to show
free-of = { $free } free of { $total }
used-share = { $share } used

## Startup Apps

card-startup = When You Log In
no-startup = No startup apps
no-startup-line = Apps you set to start when you log in show here.

## Preferences

page-general = General
page-appearance = Appearance
page-tools = AI Tools
page-keyboard = Keyboard
page-about = About
page-general-about = How Rivet Gauge behaves
page-appearance-about = Colors, style and text size
page-tools-about = What AI assistants can use, and when they ask
page-keyboard-about = Keys and what they do
prefs-readings = Readings
prefs-every = Read again every
prefs-seconds = { $count ->
    [one] Second
   *[other] { $count } seconds
}
prefs-everyone = Show every user's processes
prefs-tree = Show processes as a tree
prefs-ask-first = Ask before ending a process
prefs-window = Window
prefs-sidebar = Show the sidebar
about-line = Shows what the computer is busy with, and ends the programs that hog it.

## Keyboard actions: menu items, Quick Actions and the Keyboard page.

action-find = Find a Process
action-processes = Processes
action-resources = Resources
action-file_systems = File Systems
action-startup = Startup Apps
action-tree = Show as a Tree
action-everyone = Every User's Processes
action-refresh = Refresh
action-sidebar = Show Sidebar
action-end_process = End Process
action-force_quit = Force Quit
action-end_tree = End Process Tree
action-pause = Pause
action-continue = Continue
action-properties = Properties
action-about = About Rivet Gauge
# Cards on the Keyboard page.
group-process = Process
group-help = Help
key-close-preferences-or-a-dialog = Close Preferences or a dialog
key-choose-the-process-above-or-below = Choose the process above or below
keys-up-down = Up, Down
