# rivetfetch

<!-- copy:lead -->
**Fetch them deets.** Your OS, kernel, uptime, packages, shell, CPU, GPU and memory in the terminal, beside Rivet the mascot, in your desktop's accent.
<!-- /copy:lead -->

**Alpha**: its releases are pre-releases ([every version](https://rivetsoft.github.io/releases/?app=fetch)).

Rivet is drawn from his pixel art (`docs/mascot/pixel/rivet-pixel.png`), two pixels to a
character cell, so he looks the same as on the website. It needs a terminal with color; plain
output leaves him out.

![rivetfetch in Rivet Terminal, beside the mascot](../../docs/screenshots/rivet-fetch-wide.png)

- **In your colors.** The keys take the desktop's accent, from the same color files the other
  Rivet apps follow, so a new wallpaper recolors them too.
- **Fast.** Every module runs at once; it takes about 30 ms.
- **Short by default:** OS, host, kernel, uptime, packages, shell, window manager, CPU, GPU and
  memory. Screens, theme, disk, battery, the Rivet apps installed and more are in
  `rivetfetch --list-modules`.
- **Takes fastfetch logos.** A text logo file with `$1` to `$9` for its colors works as it is.

## Using it

```sh
cargo build --release -p rivet-fetch
target/release/rivetfetch
rivetfetch --logo none                       # the facts alone
rivetfetch --modules os,kernel,memory,rivet  # what to show, in that order
rivetfetch --pipe                            # no color, for scripts
rivetfetch --list-modules
```

`--structure os:kernel` works as well as `--modules`, as fastfetch takes it. Color is left out
when the output isn't a terminal or `NO_COLOR` is set.

## Settings

`~/.config/rivet-fetch/settings`, one `key=value` per line:

```
logo=none             # mascot, none, or a path to a logo file
modules=title,separator,os,host,kernel,uptime,memory,rivet
color=auto            # auto, always or never
```

Command-line options win over the file.

## Where the facts come from

Nearly everything is read from the kernel's own files (`/proc`, `/sys`, `/etc/os-release`), with
no programs run. The exceptions: the shell's version (`SHELL --version`), the GTK look
(`gsettings`, then GTK's `settings.ini`), and RPM's package count (`sqlite3` on its database, or
`rpm -qa` once, kept until the database changes). The screens' current modes come from the
Wayland compositor, their names from each monitor's EDID. A module that can't find out shows
nothing.
