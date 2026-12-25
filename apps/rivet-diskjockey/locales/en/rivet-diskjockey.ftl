### Rivet Disk Jockey: looks after the computer's drives and writes disk images to USB sticks.

## Command line

help-title = Rivet Disk Jockey: looks after your drives, and writes images to USB sticks
help-usage = Usage:
help-open = Open the window
help-image = Open with an image ready to write
help-device = Show a drive
help-screenshot = Draw the window with sample data and save it
help-desktop-entry = Add Rivet Disk Jockey to the app launcher for this user
help-mcp = Serve its tools to AI assistants, on standard input and output
help-version = Print the version
# $path is the file that was written.
cli-added = Added { $path }
# $option is what was typed.
cli-unknown-option = unknown option { $option }

## Menus, tooltips and keys

menu-file = File
menu-edit = Edit
menu-view = View
menu-help = Help
# Menu item: opens a file picker for a disk image (.iso, .img).
action-open = Choose Image…
action-sidebar = Show Sidebar
action-about = About Rivet Disk Jockey
tip-menu = Menu
tip-hide-sidebar = Hide the sidebar
tip-show-sidebar = Show the sidebar
# Tooltip of the button that reads the list of drives again.
tip-reload = Read the drives again
close-preferences-or-a-dialog = Close Preferences or a dialog

## Sidebar

sidebar-drives = Drives
# Heading over the one row that writes a disk image to a drive.
sidebar-images = Images
empty-drives = No drives found
empty-drives-hint = Plug one in and it shows up here.

## A drive's page

card-drive = Drive
drive-model = Model
drive-size = Size
# Row label: USB, SATA, NVMe and so on.
drive-connection = Connection
drive-device = Device
# Row label for the kind of partition table, MBR or GPT.
drive-table = Partition table
# Row label for the drive's own self-check (SMART).
drive-health = Health
bus-card = Memory card
# A disk image attached as if it were a drive.
bus-file = Image file
bus-internal = Internal
health-good = Good
health-failing = Failing
# $n is the drive's temperature.
health-celsius = { $n } °C
health-hours = { $count ->
    [one] { $count } hour powered on
   *[other] { $count } hours powered on
}
health-bad-sectors = { $count ->
    [one] { $count } bad sector
   *[other] { $count } bad sectors
}
# Shown where the buttons would be. UDisks is the system service that manages drives.
needs-udisks = Changing drives needs UDisks, which isn't running.
button-eject = Eject
button-power-off = Power Off
# Opens the Write Image page with this drive chosen.
button-write-here = Write Image Here
button-format-drive = Format Drive…

## Partitions

# A filesystem that covers the whole drive, with no partitions.
volume-whole = Whole drive
volume-numbered = Partition { $n }
# Both are sizes, such as "11.4 GB" and "32.0 GB".
volume-used = { $used } of { $size } used
volume-mounted = Mounted at { $path }
volume-unmounted = Not mounted
volume-swap = In use as swap
fs-none = No filesystem
fs-swap = Swap
fs-encrypted = Encrypted
button-mount = Mount
button-unmount = Unmount
button-rename = Rename…
# Checks the filesystem for errors.
button-check = Check
button-format = Format…

## Writing an image

# Title of the page and its sidebar row.
write-title = Write Image
card-image = Image
# The drive the image will be written to.
card-target = Drive
button-choose-image = Choose Image…
picker-title = Choose an Image
picker-images = Disk images
write-sha256 = SHA-256 (optional)
# Placeholder in the SHA-256 field.
write-sha256-hint = Paste the checksum from the download page
write-sha256-wrong = A SHA-256 checksum is 64 letters and digits.
write-no-drive = Plug in a USB drive or memory card.
# Checkbox, also in Preferences.
write-verify = Check the drive after writing
button-write = Write…
# Three progress headings. $image is a file name, $drive a drive's name.
phase-checking = Checking { $image }
phase-writing = Writing { $image } to { $drive }
phase-verifying = Reading back { $drive }
# $done and $speed are sizes; $speed is per second.
write-progress = { $percent }% · { $done } · { $speed }/s
button-stop = Stop
ended-done = { $drive } is ready
ended-done-verified = { $image } was written and read back correctly.
ended-done-written = { $image } was written.
ended-failed = { $image } wasn't written
button-write-another = Write Another

## Questions

# $drive is the drive's model, $size its size.
confirm-write-title = Erase { $drive } ({ $size })?
confirm-write-line = Everything on it is replaced by { $image }.
button-write-confirm = Write Image
# $volume is a partition's name.
confirm-format-volume = Format { $volume } on { $drive } ({ $size })?
confirm-format-drive = Format { $drive } ({ $size })?
confirm-format-line = Everything on it is erased.
button-format-confirm = Format
field-name = Name
rename-title = Rename Partition
button-rename-confirm = Rename
confirm-stop-title = Stop writing?
confirm-stop-line = The drive is left half written.
button-stop-confirm = Stop Writing
button-keep-writing = Keep Writing

## Status messages

doing-eject = Ejecting { $name }…
done-eject = { $name } is safe to remove
doing-power-off = Powering off { $name }…
doing-mount = Mounting { $name }…
done-mount = Mounted at { $path }
doing-unmount = Unmounting { $name }…
done-unmount = Unmounted { $name }
doing-check = Checking { $name }…
done-check = { $name } has no errors
doing-format = Formatting { $name }…
done-format = Formatted { $name }
doing-rename = Renaming…
done-rename = Renamed

## What went wrong

fail-check = { $name } has errors
fail-gone = The drive changed or was unplugged.
fail-dismissed = The password window was closed.
fail-not-allowed = You aren't allowed to change this drive.
fail-busy = The drive is in use. Close what's open on it and try again.
fail-checksum = The image doesn't match the SHA-256 checksum, so nothing was written.
fail-differs = The drive read back differently. It may be worn out or fake.
fail-too-big = The image is bigger than the drive.
fail-cancelled = Stopped before it finished.
fail-corrupt = The compressed image is damaged.
# The file is a .zip, .7z or .bz2.
fail-packed = Unpack this file first, then choose the image inside.
fail-image-on-target = The image is on the drive you're writing to.
# Writing or reading back failed partway.
fail-io = The drive stopped answering. It may have been unplugged, or it may be failing.
# The image file was different by the end of writing than when its SHA-256 was checked.
fail-changed = The image changed while it was being written. Make sure it has finished downloading, then write it again.
fail-stopped = It stopped without saying why.

## Why a drive is never erased

refusal-system = This drive runs your system, so it's view only.
refusal-internal = Internal drives are never erased here.
refusal-optical = Disc drives can't be written here.
refusal-read-only = The drive is read-only.
refusal-empty = There's nothing in the drive.
refusal-in-use = Part of the drive is unlocked or in use by another volume.

## Preferences and About

prefs-general-about = How Rivet Disk Jockey behaves
prefs-appearance-about = The style, colors and text size
prefs-tools-about = What AI assistants can use, and when they ask
prefs-keyboard-about = Keys and what they do
prefs-writing = Writing images
prefs-window = Window
prefs-sidebar = Show the sidebar
about-line = Looks after your drives, and writes images to USB sticks.
tool-list_drives = List drives
tool-list_drives-about = The computer's drives and partitions, with sizes, filesystems, mount points and health.
