### Rivet Fetch, the computer at a glance in the terminal (apps/rivet-fetch, program rivetfetch). English is the source.

## rivetfetch --help and what it prints. Keep the options, NAME, FILE, LIST, WHEN, $1 to $9 and the settings lines as they are.

# The whole of --help. The descriptions start in the 26th column, as in English.
help =
    rivetfetch: this computer at a glance in the terminal, beside Rivet the mascot

    Usage: rivetfetch [OPTIONS]

      -l, --logo NAME|FILE   The picture: mascot, none, or a logo file
                             (fastfetch logo files work, with $1 to $9 for colors)
      -m, --modules LIST     What to show and in what order, as a comma-separated list
          --color WHEN       Color the output: auto, always or never
          --pipe             Plain text with no color, for scripts
          --list-modules     List the modules
          --list-logos       List the built-in logos
      -h, --help             Show this help
      -V, --version          Show the version

    Settings in ~/.config/rivet-fetch/settings, one per line:
      logo=none
      modules=title,separator,os,kernel,uptime,memory,rivet
      color=auto

## What --list-modules says of each module, after its name. Lower case.

module-title = user and host name
module-separator = a line under the title
module-os = the system's name and version
module-host = the computer's model
module-kernel = the kernel's version
module-uptime = how long since the computer started
module-packages = installed packages, by package manager
module-shell = the shell rivetfetch runs in
module-display = each screen's size and refresh rate
module-wm = the window manager or desktop
module-theme = the GTK theme
module-icons = the icon theme
module-font = the interface font
module-cursor = the cursor theme
module-terminal = the terminal rivetfetch runs in
module-cpu = the processor
module-gpu = the graphics cards
module-memory = memory in use
module-swap = swap in use
module-disk = space used on the root drive
module-battery = the battery's charge
module-locale = the language setting
module-rivet = which of Rivetsoft's apps are installed
module-rivet-memory = memory each of Rivetsoft's running apps uses
module-colors = the terminal's 16 colors
module-break = an empty line

## Errors. Sentences; keep the options and module names.

# $value is what was typed.
error-color = --color takes auto, always or never, not "{ $value }".
# $option is an option, such as --logo.
error-needs-value = { $option } needs a value. Run rivetfetch --help to see them.
# $option is what was typed.
error-unknown = rivetfetch doesn't know "{ $option }". Run rivetfetch --help to see what it takes.
# $names are module names, joined with commas.
error-no-module = rivetfetch has no module called { $names }. Run rivetfetch --list-modules to see them.
# $path is a file; $names the built-in logos.
error-logo = Couldn't read the logo { $path }: { $error }. Use a file or one of: { $names }.

## The labels down the side, before ": ". Keep them short; OS, CPU, GPU and WM are kept as they are in most languages.

key-os = OS
# The computer's model.
key-host = Host
key-kernel = Kernel
key-uptime = Uptime
key-packages = Packages
key-shell = Shell
# A screen.
key-display = Display
# $name is its connector, such as "eDP-1".
key-display-named = Display ({ $name })
# The window manager.
key-wm = WM
key-theme = Theme
key-icons = Icons
key-font = Font
key-cursor = Cursor
key-terminal = Terminal
key-cpu = CPU
key-gpu = GPU
key-memory = Memory
key-swap = Swap
# $path is where the drive is, such as "/".
key-disk = Disk ({ $path })
key-battery = Battery
# $model is the battery's.
key-battery-named = Battery ({ $model })
key-locale = Locale
key-rivet = Rivet
key-rivet-memory = Rivet memory

## The values.

# Between the parts of an uptime: ", " in "3 days, 2 hours, 5 mins".
uptime-separator = {", "}
# Uptime: "3 days, 2 hours, 5 mins", joined with ", ".
uptime-days = { $count ->
    [one] { $count } day
   *[other] { $count } days
}
uptime-hours = { $count ->
    [one] { $count } hour
   *[other] { $count } hours
}
uptime-minutes = { $count ->
    [one] { $count } min
   *[other] { $count } mins
}
# A screen's size after its resolution: "2880x1920 in 14"". $inches is its diagonal; keep the " for inches.
display-inches = { $size } in { $inches }"
# Whether a screen is the laptop's own. Shown in [ ].
display-builtin = Built-in
display-external = External
# Shown in [ ].
battery-charging = Charging
battery-discharging = Discharging
# Plugged in, neither charging nor discharging.
battery-ac = AC Connected
# After the Rivet apps installed. $apps are their names, joined with ", ".
shell-running = { $apps } (Shell running)
# The terminal, when rivetfetch runs over SSH.
terminal-ssh = SSH session
# A text console with no terminal app.
terminal-console = console
