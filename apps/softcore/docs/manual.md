# Softcore: the manual

Everything Softcore does, in one page. The short version is the [README](../README.md).

Softcore works the way [niri](https://github.com/YaLTeR/niri) does, and is written from
scratch: niri's behavior was studied from the outside (what it advertises to clients, what
`niri msg` says), none of its code is here. Windows sit in columns on a strip that runs off
both sides of the screen; each display has its own stack of workspaces, with an empty one
always last. When a display is unplugged its workspaces move to another display, and go back
to it when it returns. With no display left they wait for the next one.

Softcore is early. It runs on displays of its own, in a window of another desktop and with no
screen at all. On real hardware it has been started from a TTY and from a login screen, and
used with real keyboards and mice and screen sharing to real apps through xdg-desktop-portal. The other two are checked by the tests and by hand.
What hasn't been checked yet is under *What isn't built yet*.

## Build and run

Needs clang (libclang, for the PipeWire bindings) and the usual compositor libraries with
their headers: libseat, libinput, libudev, libgbm, libdrm, libxkbcommon, EGL, Wayland, PipeWire
and libdisplay-info. On FreeBSD, see [On FreeBSD](#on-freebsd).

```sh
cargo build --release -p softcore
softcore                # from a desktop: opens in a window. From a TTY: takes the displays.
softcore --headless     # a display in memory, for checks and screenshots
softcore --spawn foot   # run something once started
```

In a window, Mod is Alt (the desktop outside keeps Super); on displays of its own it is Super.
To try a new build inside a running Softcore, start it from a terminal there (it opens in a
window) and press Mod+Shift+Escape on that window: it then gets every key, the outer
Softcore's bindings included, and its border turns the opposite color to say so. The same
keys take them back. `mod=super` in the inner one's settings (`SOFTCORE_CONFIG=FILE`) makes it
answer to the keys it will have on displays of its own.

With `mod=super` a Softcore in a window also asks the desktop it is on for its key
bindings, as a remote desktop or a virtual machine does. niri gives them while the window has
the focus, and takes them back with its own key (Mod+Escape by default). A Softcore outside
doesn't answer that request yet: there, Mod+Shift+Escape does it by hand.
Mod+Shift+/ shows every key. The ones to know first: Mod+Return a terminal, Mod+Space the
launcher, Mod+Q close, Mod+arrows move the focus, Mod+Shift+arrows move the window (and with Ctrl
as well, left and right take it to the next display), Mod+Ctrl+Left and Right go to the
next display, Mod+R the
next column width, Mod+Shift+Minus and Mod+Shift+Equal a shorter or taller window (it sits in
the middle of the height; Mod+Ctrl+R gives it all the height back), Mod+F a column as wide as the screen, Mod+Page Up and Down the workspaces, Mod+Shift+` puts a
window away in the scratchpad and Mod+` shows it floating over whatever is in view (and puts
it away again),
Mod+Shift+E leave.

## Installing

```sh
./install.sh               # builds Softcore, then asks for your password to install it
./install.sh --uninstall   # takes it all away again
```

The same `install.sh` is in each release's download, `softcore-VERSION-x86_64-linux.tar.gz`,
where it installs the program beside it instead of building one.

That installs Softcore on its own for everyone on the machine, and it is in the login
manager's list of sessions, as Softcore, from the next time you log out:

| What | Where |
| --- | --- |
| The program | `/usr/local/bin/softcore` |
| The entry login managers list | `/usr/share/wayland-sessions/softcore.desktop` |
| What that entry starts: your own Softcore from `~/.local/bin` (Rivet Manager's), else this one | `/usr/local/bin/softcore-session` |
| What makes the session one to systemd | `/usr/lib/systemd/user/softcore-session.target` |
| The portal's files (which backend answers what: [What apps that aren't Rivet's get](#what-apps-that-arent-rivets-get)) | `/usr/share/xdg-desktop-portal/portals/softcore.portal`, `/usr/share/xdg-desktop-portal/softcore-portals.conf` |

From the source code the script is `cargo build --release` and then `sudo softcore install --system`, which a
built Softcore can do on its own. For a package, `DESTDIR=/some/root softcore install
--system` writes the same files under that folder.

On Arch, the same comes as two packages from Rivetsoft's repository: `softcore` is the
compositor, and `softcore-session` adds its entry to the login screen. To sign in to Softcore
on its own, install both: `sudo pacman -S softcore-session`.

### Softcore in the Rivetsoft desktop

Installing the Rivetsoft desktop (the `rivet-desktop` package, Rivet Mixtape, or Rivet Manager
and rivet-tui, which install Softcore for you) puts Rivetsoft in the login screen's list instead
of Softcore: one entry for the whole desktop, as GNOME and Plasma have one each, whatever their
compositor is called. Its entry, `rivetsoft.desktop`, starts `rivetsoft-session`, which starts
the same Softcore (your own from `~/.local/bin` first) with `XDG_CURRENT_DESKTOP=Rivetsoft:softcore`
and `XDG_SESSION_DESKTOP=rivetsoft`. Softcore keeps those names for everything it starts:
Rivetsoft first, for what is the desktop's own (its default apps, `rivetsoft-mimeapps.list`),
and softcore after it, so what is made for Softcore (its portals.conf, startup apps with
`OnlyShowIn=softcore`) still finds it. Everything else about the session is the same.

| What | rivet-desktop | Rivet Manager and rivet-tui |
| --- | --- | --- |
| The entry login managers list | `/usr/share/wayland-sessions/rivetsoft.desktop` | the same |
| What it starts | `/usr/bin/rivetsoft-session` | `/usr/local/bin/rivetsoft-session` |

Updating to this from a Softcore entry Rivet Manager wrote takes that entry away, unless
Softcore is also installed for everyone by hand (`/usr/local/bin/softcore`); updating
`softcore` with pacman takes its entry away unless `softcore-session` is installed. Rivet
Greeter then offers Rivetsoft to whoever signed in to Softcore before, once: pick Softcore at
the login screen after that and it stays picked.

Without root, `softcore install` puts the session target and the portal's files under your
home (`~/.config`, `~/.local/share`). That is enough for the file picker and screen sharing
when you start Softcore from a TTY yourself, but a login manager won't list it.
`softcore uninstall`, with `--system` or without, takes away what the matching install
wrote.

### As greetd's login screen

`softcore --greeter COMMAND` shows one program and nothing else, and stops when it ends. It's
for a greeter run by greetd, such as [Rivet Greeter](https://github.com/rivetsoft/apps/tree/main/apps/rivet-greeter),
in place of cage. In `/etc/greetd/config.toml`:

```toml
[default_session]
command = "softcore --greeter rivet-greeter"
user = "greeter"
```

The program gets `WAYLAND_DISPLAY` as any other does. Around it Softcore starts no session:
no screen-sharing service, no systemd session target, no X11 programs, and nothing from
`spawn=` in the settings (the greeter's user has none anyway). The greeter can use the layer
shell or a window; either covers the screen. When it ends, after someone signs in, Softcore
leaves and greetd starts their session.

### On FreeBSD

Softcore builds and runs on FreeBSD 15 (x86_64), as an alpha. Each release has a FreeBSD
download, `softcore-VERSION-x86_64-freebsd.tar.gz`, whose `install.sh` installs it for everyone
as on Linux. Rivet Manager and rivet-tui install it there too, for you alone, but don't put it on
the login screen: that takes `install.sh` or `sudo softcore install --system`.

The libraries, the GPU drivers and seatd come from FreeBSD's packages:

```sh
sudo pkg install wayland libinput libudev-devd seatd mesa-libs mesa-dri libdrm libxkbcommon libdisplay-info drm-kmod
sudo pkg install xwayland-satellite    # for X11 programs
```

Then, once:

- **The GPU's driver:** `sudo sysrc kld_list+=i915kms` for Intel, `amdgpu` or `radeonkms` for AMD,
  then restart. `/dev/dri` appears once it's loaded.
- **The seat:** `sudo sysrc seatd_enable=YES && sudo service seatd start`. seatd hands out the
  displays and input devices to the `video` group, so join it: `sudo pw groupmod video -m $USER`,
  then log in again.
- **Keyboards and mice:** libinput reads them through evdev, which needs
  `kern.evdev.rcpt_mask` to be 12 (FreeBSD 15's default). Check with `sysctl kern.evdev.rcpt_mask`;
  if it isn't, put `kern.evdev.rcpt_mask=12` in `/etc/sysctl.conf`.
- **A runtime folder:** Softcore needs `XDG_RUNTIME_DIR`. A login manager usually sets it; from
  a console, make one that only you can read and export it before starting Softcore.

Start it from a console with `softcore`, or let a login manager list it: `install.sh` puts its
entry in `/usr/local/share/wayland-sessions`, where FreeBSD's login managers look. Built from
the source code it needs no clang, since FreeBSD leaves PipeWire out.

What's different from Linux:

- **Screen sharing** is Linux-only for now: the PipeWire library Softcore shares through
  doesn't build on FreeBSD, so `softcore msg cast` and the portal's screen sharing say so.
  Screenshots work.
- **Freezing apps in the background** is off: FreeBSD has neither the cgroup freezer nor the
  pidfds it pauses apps with.
- **No systemd:** there's no session target, so programs started with the session come from
  `spawn=` in the settings.

## What it shares with Rivet

Softcore uses the Rivet apps' shared crates, from the same repository, and anything it draws
itself goes through them:

- **`rivet-look`**: the border of the focused window is the Rivet accent, followed live with
  the desktop's colors (a new wallpaper, another palette or light for dark in Rivet Shell
  recolors the borders and panels at once: the files are watched); the other
  borders, the color behind everything and the corner radius come from the same theme.
  The desktop's Modern or Retro style comes from it too (see Borders).
  Softcore's own panels (the keys, the question before leaving, the note about settings that
  couldn't be read) are egui in that theme.
- **`rivet-kit`**: those panels are painted in memory by its software renderer, the way Rivet
  Shell paints its own.
- **`rivet-xdg`**: the user's folders.

A change to one of them reaches Softcore in the same pull request, and CI checks Softcore
whenever one of them changes.

Rivet Shell runs under Softcore (panels, dock, wallpaper, launcher: they are layer-shell
surfaces). Its workspaces item, window title, dock and log out work once the shell knows
Softcore by name: a `Compositor::Softcore` that asks `softcore msg` what it asks `niri msg`,
since the answers have the same fields. Softcore puts itself on the PATH of what it starts,
so `softcore msg` is found wherever Softcore was started from. The shell's Displays page
and window look settings work too, through a file of their own that the settings include
(see *Displays*).

## Settings

One file, `~/.config/softcore/settings`, that you and a settings window both edit. It is
`key=value` lines like every Rivet app's:

```
# Look
gaps=8
border=3
border_active=#e66100

# Keys
bind.Mod+T=spawn foot
bind.Mod+E=

# Displays
output.DP-5=mode=2560x1440@59.951 scale=1.5 position=0,0
output.eDP-1=off

spawn=rivet-shell
env.MOZ_ENABLE_WAYLAND=1
```

What makes it work from both sides:

- **Every plain setting is one key with one typed value**, listed with its type, range,
  default, label and group in one table (`SETTINGS` in `crates/softcore-settings`). The reader
  checks values against that table, and a window can draw its controls from it: a whole
  number in a range is a slider, `true`/`false` a switch, a few words a menu, `#rrggbb` a
  color well. `softcore settings describe` prints the table as JSON.
- **Things there are many of have a name in their key** (`bind.KEYS`, `output.NAME`,
  `env.NAME`, `rule.NAME`, `layer.NAME`, `workspace.NAME`, `scratchpad.NAME`,
  `chord.KEYS`), so each is one line that can be found and changed. An empty binding
  (`bind.Mod+E=`) takes a default away. `spawn` is a plain list, in order.
- **A change touches one line.** The writer (`SettingsFile`) puts the new value where the
  old one stood and leaves comments, blank lines, the order of things and keys it doesn't
  know alone. So a file tidied by hand stays tidy after a window changes something, and the
  window shows what was typed by hand.
- **Order doesn't matter** between different keys, and an empty value means "follow": the
  edges follow `gaps`, colors and the radius follow Rivet.
- **Softcore reads the file again the moment it changes**, whoever changed it.

```sh
softcore settings                    # every setting and its value; a star marks ones in the file
softcore settings set gaps 16        # checked first, then one line changed
softcore settings set bind.Mod+T spawn kitty
softcore settings unset gaps         # back to the default
softcore validate                    # what couldn't be read, without starting anything
```

Lines that can't be read are listed in a panel on screen and the rest still applies; keys
Softcore doesn't know are skipped, so a newer file still loads. `include=FILE` reads another
file in place for those who split theirs up; a change made through `SettingsFile` always goes
where it has the last word.

The crate has no compositor or toolkit in it. Under Softcore, Rivet Shell's Settings has a
Softcore page with these settings and the key bindings; it asks Softcore itself (`softcore
settings describe`, `set`, `unset`) and changes one line at a time.

The plain settings: `gaps`, `gaps_out`, `border`, `radius`, `border_active`,
`border_inactive`, `border_active_to`, `border_inactive_to`, `border_angle`,
`border_style`, `border_style_inactive`, `border_sweep`, `wobbly`,
`open_effect`, `close_effect`, `minimize_effect`,
`inactive_opacity`, `shadows`, `shadow_size`, `shadow_offset`,
`shadow_opacity`, `shadow_color`, `blur`, `blur_strength`, `blur_layers`, `animations`,
`animation_speed`, `spring`, `spring_strength`, `scroll`, `overview_zoom`, `tab_bar`, `column_widths`, `center_short_columns`, `scratchpad_size`, `default_width`, `theme`,
`accent`, `follow_desktop_colors`, `background`, `mod`, `default_binds`, `chord_panel`,
`chord_vim`, `xwayland`, `xkb_layout`,
`xkb_variant`, `xkb_options`, `repeat_delay`, `repeat_rate`, `sticky_keys`, `slow_keys`,
`slow_keys_delay`, `bounce_keys`, `bounce_keys_delay`, `numlock`, `layout_per_window`,
`tap_to_click`, `tap_and_drag`, `disable_while_typing`, `click_method`, `scroll_method`,
`natural_scroll`, `mouse_natural_scroll`, `mouse_speed`, `mouse_accel`, `touchpad_speed`,
`touchpad_accel`, `left_handed`, `middle_click_paste`, `scroll_speed`, `lid_off_when_docked`, `cursor_theme`, `cursor_size`, `screenshot_dir`, `screenshot_edit`, `gestures`,
`gesture_up_down`, `gesture_speed`, `touch_gestures`, `touch_clicks`, `touch_edge_top`, `touch_edge_bottom`, `touch_output`, `pen_output`, `pen_button_1`, `pen_button_2`, `zoom_follows`, `zoom_step`, `zoom_max`, `session_restore`. `softcore settings` says what each is.

A binding's value is an action, named as niri names them (`focus-column-left`,
`move-column-to-workspace 3`, `set-column-width +10%`, `set-window-height 60%`, …), with `allow-when-locked` before it
for keys that should work on the lock screen. `Mod` is Super on displays of its own and Alt
in a window. The actions and the default bindings are in `crates/softcore-settings/src/lib.rs`.

`title="…"` before the action says what the keys panel (Mod+Shift+/) shows for a binding, in
place of the action's own words, and `title=""` leaves it out of the panel. When the list is
longer than the screen, scroll it with the arrow keys, Page Up and Page Down, the mouse wheel or
touch:

```
bind.Mod+T=title="Terminal" spawn rivet-terminal
bind.Mod+Shift+P=title="" spawn some-script
```

### Sticky, slow and bounce keys

For hands that find some keys hard, Softcore does what X11's AccessX did, since xkbcommon
leaves it to the compositor. Each is off until turned on, and changes take effect at once.

- `sticky_keys`: Shift, Ctrl, Alt or Super pressed and let go alone stays down for the next
  key, so Ctrl, then C copies. Several add up (Ctrl, Shift, then T). Pressed twice, a modifier
  stays down until it's pressed a third time. One held through another key works as usual.
  Softcore's own bindings see the modifiers too, so Mod, then Q closes a window.
- `slow_keys`: a key counts only once it has been held `slow_keys_delay` milliseconds (300);
  one let go sooner never happened.
- `bounce_keys`: a key pressed again within `bounce_keys_delay` milliseconds (300) of being
  let go is ignored.

### The on-screen keyboard

Mod+Alt+K shows and hides Rivet Shell's on-screen keyboard (it runs `rivet-shell msg osk`),
which types through the virtual keyboard Softcore gives trusted programs. Turn the keyboard
on, and pick how it shows, in Rivet Shell's Settings, on the Accessibility page.

### Input methods

Chinese, Japanese and Korean are typed through an input method: fcitx5 (with
`fcitx5-chinese-addons`, `fcitx5-mozc` or `fcitx5-hangul`) or IBus. Softcore gives it the
keys of whatever text field has the keyboard and shows its list of candidates by the caret:
under it, or above it at the bottom of the display.

```
spawn=fcitx5 -d
env.XMODIFIERS=@im=fcitx
```

Rivet's apps, GTK and Qt reach the input method through Wayland's text input, so
`GTK_IM_MODULE` and `QT_IM_MODULE` stay unset. `XMODIFIERS` is for X11 programs only (through
xwayland-satellite), where fcitx5 draws its own list. Rivet Shell's Settings writes both
lines from the Input methods card on its Desktop page, and its Input Source panel item shows
and switches the input method in use.

Only one input method can run at a time. Rivet Shell's on-screen keyboard comes up for text
fields on its own only while no input method runs, so it never gets in the way of fcitx5 or
IBus. While one runs, open the keyboard from its panel item or with Mod+Alt+K.

Without an input method, `xkb_layout=us,de` gives the keyboard two layouts:
`softcore msg keyboard-layout next` switches, and the same panel item shows which is in use.

They apply to keyboards, not to on-screen or virtual keyboards. The modifiers are told by
evdev's codes, so a layout that moves Ctrl to Caps Lock (`ctrl:nocaps`) isn't sticky there yet.
With `--headless`, `softcore msg debug key CODE press|release` sends a key by its evdev code
through them. `debug button CODE press|release` presses a pointer's button (272 is the left one).

### Chords

A binding can be several keys pressed one after another, with commas between them:

```
bind.Mod+G,T=spawn rivet-terminal
bind.Mod+G,W,F=title="Browser" spawn firefox
bind.Mod+G,W,M=spawn thunderbird
chord.Mod+G=Go to
chord.Mod+G,W=Internet
```

The first keys open the chord, and a list in the Rivet look shows what can come next: each
key with what it does, and a `›` on those that lead on to more keys. Take the next step by
pressing its key, or go up and down the list with the arrow keys and press Enter. Backspace
goes back a step, Escape leaves, and so does any key that isn't part of the chord. Mod can
stay held for the keys after the first.

- `chord.KEYS=Name` names the list those keys open; without one it shows the keys.
- `title="…"` on a binding is what its line says, and `title=""` keeps it off the list while
  it still works.
- `chord_panel=false` shows nothing: the keys work the same, and the arrow keys are no
  longer taken.
- `chord_vim=true` adds J and K for down and up, L to take and H to go back. A step of the
  chord on one of those letters still wins.
- Keys that begin a chord are no longer a binding of their own: `bind.Mod+W,F=…` takes
  Mod+W away from what it did.

## Rules

Lines that say how particular things are treated. What follows the `=` is words with spaces
between; a word that holds a space goes in quotes, and `*` in a program's name or a title
stands for anything. Capitals don't matter.

### Windows

```
rule.video=app-id=mpv floating opacity=1
rule.chat=app-id=*discord* workspace=chat focus=false
rule.notes=title="* - Notes" width=30% border=off shadow=off
```

`app-id=` and `title=` say which windows the line is about (both, when both are given; every
window, when neither is). `tag=` narrows it to the windows whose program gave them that tag
(xdg-toplevel-tag, such as `tag=settings`; `softcore msg windows` shows each window's `tag`). The
rest is what those windows get:

| Word | What it does |
| --- | --- |
| `floating`, `tiled` | Opens floating over the columns, or in a column whatever it asked for. |
| `workspace=NAME` or `=N` | Opens on that workspace. |
| `output=NAME` | Opens on that display. |
| `width=40%` | The width of its column. |
| `maximized`, `fullscreen` | Opens as wide as the screen, or with the whole screen. |
| `focus=false` | Opens without taking the focus. |
| `scratchpad=NAME` | Opens put away in that scratchpad. |
| `opacity=0.9` | How solid it is, with the focus or without. Without this, `inactive_opacity` applies. |
| `border=off`, `shadow=off`, `blur=off` | Drawn without one. |
| `border-style=glow`, `border-style-inactive=solid` | Its border's style with the focus and without, whatever `border_style` and `border_style_inactive` say (see *Borders*). |
| `open-effect=melt`, `close-effect=burn`, `minimize-effect=fade` | How it opens, closes and is put away, whatever `open_effect`, `close_effect` and `minimize_effect` say (see *Window effects*). |
| `sweep=off`, `sweep=focus`, `sweep=loop` | The light around its border, whatever `border_sweep` says. |
| `title-bar=on`, `title-bar=off` | Has Softcore's title bar, or doesn't, whatever `title_bars` says. |
| `freeze=on`, `freeze=off` | Its app may be frozen while out of sight, or never is, whatever `freeze_background` says (see *Freezing apps in the background*). |

When several lines fit a window, each word is taken from the last line that has it. The top
group is used once, as the window opens; the last six rows follow the window, so a title
that changes can change how it looks. The name after `rule.` is only there so the line can
be found and changed.

### The shell's surfaces

Panels, wallpapers and launchers go by the name each gives itself, which `softcore msg
layers` lists:

```
layer.rivet-panel=opacity=0.9 blur shadow
layer.notif*=blur=off
```

`opacity`, `blur` (on, or off even where the surface asked for it) and `shadow`. `blur_layers`
still works and means the same as `blur` here.

### Workspaces with names

```
workspace.chat=output=DP-2 scroll=vertical
workspace.mail=layout=floating
```

A named workspace is always there, empty or not, first in its display's stack in the order
the lines stand. `output=` says which display it is made on (and goes back to when that
display returns); `scroll=` which way it scrolls; `layout=` whether its windows sit in
columns or float (see [Floating workspaces](#floating-workspaces)). A display with nothing on it yet starts on
its first named workspace.

Anywhere a workspace is given by number it can be given by name: `focus-workspace chat`,
`move-column-to-workspace mail`, `workspace=chat` in a rule. A name is found on whichever
display it is, and going to it takes the focus there. `softcore msg workspaces` and
ext-workspace give the name.

### Scratchpads with names

```
scratchpad.term=app-id=scratch-term command="foot --app-id scratch-term" size=0.6
bind.Mod+N=toggle-scratchpad term
bind.Mod+Shift+N=move-window-to-scratchpad term
```

Each named scratchpad has its own key and its own windows; the scratchpad without a name
(``Mod+` ``) is separate from them all. `app-id=` and `title=` say which windows go into it as
they open. `command=` is run when it is asked for and holds nothing, and the window is shown
as soon as it opens, so one key starts the program the first time and shows and hides it
after that. `size=` is how much of the screen its window takes, in place of
`scratchpad_size`.

## Scrolling up and down

`scroll=vertical` turns the layout a quarter turn: windows sit in rows one under the other,
each as wide as the screen, and the strip scrolls up and down. `scroll=auto` does that only
on a display taller than it is wide, which suits one turned on its side; `horizontal` is
the usual way. A display's own line can say otherwise (`output.HDMI-A-1=scroll=vertical`).
A change applies as the file is saved, and the windows slide to their new places.

A workspace can go its own way too. Mod+Shift+W (`toggle-workspace-scroll`) turns the one
in view the other way, and `set-workspace-scroll horizontal|vertical|auto|default` says
which; `default` is as its display does again. A workspace told this keeps it wherever it
goes, to another display and back, until it is empty and gone. Workspaces still sit beside
one another the way their display says. `softcore msg workspaces` gives each one's `scroll`,
and `own_scroll`: what it was told, or null while it scrolls as its display does.

Everything follows the turn. Up and down go from row to row and left and right between the
windows sharing a row; a column's width settings (`default_width`, `column_widths`,
`set-column-width`) are a row's height, and `set-window-height` is a window's width in its
row. Workspaces, which sit one under the other beside sideways strips, sit side by side
here. The keys and action names stay as they are: `focus-column-left` means left on the
screen, and `consume-or-expel-window-left` means towards the row before.

## Moving a window with the pointer

Mod and the left button picks a window up out of its column (a window's own title bar does
too, when it has one). It is drawn small by the pointer, and a mark in the accent color
shows where it would go if let go of: a bar between two columns for a column of its own
there, or the upper or lower half of a window for a place above or below it in that
window's column (which adds a tab to a tabbed one). The outer quarters of a column are for
the bar, the middle for a place in it. On another display it goes to the workspace in view
there. Let go where it started, or before it has gone anywhere, and nothing moves.

Mod and the right button makes a column wider or narrower as the pointer goes left and
right. The edge nearer to where it was pressed is the one that follows the pointer: pressed
on the left half of the window, the left edge moves and the right one (and every column
after it) stays where it is, as far as the strip can be scrolled to allow that. Where
windows scroll up and down it is the row's height, the pointer goes up and down, and the
edges are the top and the bottom. On a floating window it resizes the window from the
nearest corner.

## Full screen

Mod+Shift+F (`fullscreen-window`) gives the focused window the whole display, over the
shell's panels, and a program can ask for the same (and for a display by name, which it then
moves to). It grows from where the window stood and shrinks back there. Only one window on a
workspace can be full screen at a time, and full screen ends when the focus goes to another
window (other than a dialog for it), by a key or a click, or when the same program opens a new window on that workspace:
the focus is never on something out of sight. Another program's new window, other than a dialog
for it, opens behind it without the focus, so a game keeps the display, unless that window's rule says `focus=true`.
Notifications and the launcher never end it.

Mod+Ctrl+Shift+F (`toggle-windowed-fullscreen`, niri's name) tells the program it has the
whole screen while the window stays in its place: a video or a game drops its own bars and
buttons, in a column beside the others.

## Games

What a game gets, without anything to set up:

- **Frames on time.** While a window has the whole display, Softcore draws each frame as close
  to the display's refresh as it safely can, so the game's newest frame makes that refresh
  instead of the next one. It starts with a few milliseconds spare and keeps more after a frame
  that came out late. Everywhere else a frame is drawn as soon as something changes, and the
  display shows it at its next refresh.
- **Straight to the screen.** A window with the whole display goes to the display as it is,
  with nothing drawn over it, when its buffer suits the display. It is told which formats do
  (linux-dmabuf feedback), and the pointer goes on the display's cursor plane.
- **Explicit sync** (linux-drm-syncobj) where the GPU's driver can wait on sync timelines,
  which NVIDIA's driver needs. A buffer is used only once the GPU has finished drawing it,
  whichever way it says so.
- **Presentation time** (wp-presentation-time): when each frame reached the screen, from the
  display itself, for games and video players that pace themselves.
- **Vsync without frame callbacks** (wp-fifo and wp-commit-timing). Mesa's Vulkan uses them
  for FIFO: each frame waits for the one before to have reached a refresh, or for the time it's
  meant for. A window out of sight (behind a full-screen window or the lock screen), or on a
  display that is off, goes on at about a frame a second, as its frame callbacks do, instead of
  stopping.
- **Every key.** A game, a remote desktop or a virtual machine can ask for the keys Softcore
  would take (keyboard-shortcuts-inhibit). It gets them all while it has the keyboard, except
  Ctrl+Alt+F1 to F12 and the binding for `toggle-keyboard-shortcuts-inhibit`, which takes them
  back and gives them again. `softcore msg action keyboard-shortcuts-inhibit-on` and `-off`
  do the same for the focused window. Rivet Shell's Settings uses them while it waits for you
  to press new keys.
- **No dimming mid-match.** A window that asks the screen to stay on (idle-inhibit, which SDL
  games do) keeps it on, as does an app through the portal.
- **The pointer held** in place or inside the window (pointer-constraints, relative-pointer),
  for mouse look.
- A window can say what it shows (content-type: a game, a video, a photo) and that it would
  rather tear than wait (tearing-control). `softcore msg windows` lists both, with
  `is_fullscreen`. See *Tearing* for letting it.

### Variable refresh rate

A display that can follow the game's frame rate (VRR, FreeSync, Adaptive-Sync) does when its
line says so:

```
output.DP-1=vrr=on            # always
output.DP-1=vrr=fullscreen    # only while a window has the whole display
output.DP-1=vrr=off           # never; the default
```

`softcore msg outputs` says whether a display can (`vrr_supported`) and whether it is now
(`vrr_enabled`), with the setting (`vrr_setting`). On HDMI some drivers make the screen flicker
as it turns on or off, so `vrr=on` suits HDMI better than `vrr=fullscreen`. A display that has
to be set again to switch it (`vrr_needs_modeset`) blanks for a moment each time, so there
`vrr=fullscreen` leaves it off and only `vrr=on` turns it on, for good. With it on and a
window with the whole display, the pointer moving alone doesn't make the display refresh, and
frames are drawn as soon as they come, since the display waits for them.

`softcore msg outputs` also says whether a display shows a window's own buffer now
(`direct_scanout`), whether its frames are drawn late (`drawn_late`), and how many of those
missed their refresh since Softcore started (`missed_frames`).

### Tearing

A game that would rather show each frame at once than wait for the display's refresh says so
(tearing-control; Vulkan games ask for it with vsync off). A display lets it when its line
says so:

```
output.DP-1=tearing=on     # a game with the whole display may tear
output.DP-1=tearing=off    # every frame waits for the refresh; the default
```

Only the window with the whole display tears, and only while it asks to. A frame shows as
soon as it's ready, partway down the screen, so the newest frame reaches your eyes sooner
and a line may show where the old and new frames meet. Where a frame can't be shown at once, it
waits for the refresh as usual: on Intel, a frame Softcore has drawn over (the
pointer showing on the game, say) waits. `softcore msg outputs` says whether the display is
letting a game tear (`tearing`, with the setting as `tearing_allowed`) and how many frames
were shown torn (`torn_frames`).

## Tabs

Mod+W (`toggle-column-tabbed-display`, niri's name for it) makes tabs of the focused
column's windows: each has the whole column, one shows, and a strip across the top has a
piece for each, the one showing brightest. Up and down go from tab to tab, and a click on a
piece of the strip shows its window; the keys that move a window up and down its column
change the order, and the ones that take a window into or out of a column add and remove
tabs. Mod+W again shows them all. `tab_bar` is the strip's thickness. Where windows scroll
up and down, a row's tabs are a strip down its left.

## The overview

Mod+O (`toggle-overview`; there are `open-overview` and `close-overview` too) draws
everything back: every workspace of each display at once, at half size, with the strips
running off past the edges of the screen as far as they go. `overview_zoom` says how small
(0.5 is half).

In it, a click on a window gives it the focus and a click on a workspace brings that one
into view, and either shuts the overview. The arrows move the focus, on to the next
workspace past the end of a column; the wheel goes through the workspaces, and with Shift
along the strip. Return or Escape shuts it where the focus is. The bindings all go on
working, so windows can be moved between workspaces with the view drawn back, but nothing
is typed into a window, and the windows hear nothing from the pointer. The shell's panels
stay as they are and can be used.

`softcore msg overview-state` says whether it is open, and the event stream says
`OverviewOpenedOrClosed` when that changes, both as niri does.

`softcore msg lock-state` says whether the screens are locked (`locked`) and whether the
lock screen's program is there (`lock_screen`). While locked, a window being shared or
copied is black, as the displays are. If the lock screen goes while the screens are locked,
Softcore starts one after a moment (`rivet-shell msg lock`, else `rivet-shell lock`;
`SOFTCORE_LOCK_SCREEN` names another command), and again every few seconds while there is
none.

## Touch and pens

Three fingers on a touchpad move the strip. Sideways, the columns follow them; up and down,
the workspaces do, since they're stacked that way. Four fingers up open the overview, and
four down close it. Everything tracks the fingers as they go, and when they lift it
keeps their speed and settles into place: a fast swipe goes a column or a workspace further
than a slow one. The column with the focus keeps it if it's still in full view, otherwise
the one nearest the middle takes it. Two-finger scrolling, pinches and anything with five
fingers belong to the app under the pointer.

`gesture_up_down=overview` swaps the up-and-down part: three fingers open and close the
overview, and four move the workspaces. `gesture_speed` sets how far things move for how far
the fingers go (1 is one to one), and `gestures=off` hands every swipe to the apps.

On a touchscreen, one and two fingers belong to the apps, and three are Softcore's: the
moment the third one lands, the apps are told the touch is canceled, and the three move
the strip and the workspaces (or the overview) the same way as on a touchpad, pixel for
pixel. `touch_gestures=off` leaves all of them to the apps. An app that doesn't take touch
gets the finger as the pointer: a tap is a left click and a drag holds the button down, so
title bars, the overview and older programs work by touch too (`touch_clicks=off` stops it).

A swipe in from the top edge of a touchscreen opens the overview, and closes it
again; a swipe up from the bottom edge opens the launcher (it runs `rivet-shell msg
launcher`, or what `SOFTCORE_LAUNCHER` names). The touch has to land within 12 pixels of
the edge and go 48 in. A tap on the edge is still a tap on what is there, and a touch that
goes along the edge is a drag for it. `touch_edge_top` and `touch_edge_bottom` take
`overview`, `launcher` or `nothing`, and `touch_gestures=off` turns both off with the
three-finger swipes. On the lock screen, edges do nothing.

A pen moves the pointer and gives the app under it pressure, tilt and its buttons through
tablet-v2, and its other end as an eraser. An app that doesn't take pens gets clicks
instead: the tip is the left button, and the pen's two buttons are the right and the middle.
`pen_button_1` (the lower button, nearest the tip) and `pen_button_2` change what they click as:
`right`, `middle`, `back`, `forward` or `nothing`. An app that takes pens always gets the
buttons themselves.

A tablet's pad, the buttons, rings and strips on the tablet itself, goes to the app with the
keyboard, which hears which tablet it belongs to (libinput's device group) and the mode each
group of its buttons, rings and strips is in. Apps that don't take tablets get nothing from it.

A touchscreen lies over the laptop's own screen, or the first display where there is none,
and so does a tablet. `touch_output=DP-1` puts every touchscreen over another display and
`pen_output=DP-1` every tablet; a line for one device by the name it gives itself wins over
both, and `*` stands for anything in the name:

```
input.ELAN Touchscreen=output=eDP-1
input.*Wacom*=output=DP-2
```

A display that is turned or flipped turns what lies over it too. In Rivet Shell's Settings,
the edges and the touchscreen's display are on the Softcore page under Gestures, and the
tablet's display and the pen's buttons under Pen.

With `--headless`, where there is no touchscreen, `softcore msg debug touch NAME down SLOT
X Y`, `move SLOT X Y`, `up SLOT` and `cancel` simulate touches on one called NAME (`down` says where it landed and whether the app took
the finger itself: `to` is `touch`, or `pointer` for an app without touch), and `debug pen
NAME in X Y` (`eraser X Y` for its other end), `move X Y [PRESSURE]`, `down`, `up`, `button
1|2 press|release` and `out` work a pen on a tablet called NAME. X, Y and the pressure go
from 0 to 1 across the device, so they land on the display the settings give it. `debug pad
NAME button N press|release`, `ring N DEGREES|stop`, `strip N PLACE|stop` and `mode GROUP
MODE` work the pad of the tablet called NAME: four buttons, then a ring with three modes and a
strip, each in a group with two of the buttons.
`cargo test -p softcore --test touch_tablet -- --ignored` runs Wayland clients against it.

A touchscreen or tablet is matched to the laptop's own screen (eDP, LVDS or DSI), or the first
display when there isn't one, and follows that display when it is turned or flipped. To put
it on another display, name the device; `*` stands for anything:

```
input.ELAN Touchscreen=output=eDP-1
input.*Wacom*=output=DP-2
```

The names are the ones `libinput list-devices` prints.

## The window switcher

Super+Tab (`switch-windows`) draws the windows on the workspace in view, most recently
focused first, and the selection starts on the previous one. Tap Tab again to move along.
Releasing Super switches to the window the selection landed on. Super+Shift+Tab
(`switch-windows-previous`) goes the other way. Escape leaves the focus where it was, and
so does a click outside the row. A click on a window switches to it.

Alt+\` (`switch-app-windows`, above Tab on a US keyboard) and Alt+Shift+\`
(`switch-app-windows-previous`) do the same for the windows of the app in front, on this
workspace, as Alt+Above-Tab does on GNOME. When that app has one window, nothing is drawn and
the app gets the key. Ctrl+Tab is left to the apps, for their tabs.

These are Super and Alt, not Mod. In a window of another desktop, Super+Tab stays with
that desktop: Softcore does not ask for the desktop's bindings unless `mod=super`. There Mod
is Alt, so Alt+\` and Alt+Shift+\` are the scratchpad's Mod+\` and Mod+Shift+\`, which
come first. A window
given every key (Mod+Shift+Escape, `toggle-keyboard-shortcuts-inhibit`) keeps Super+Tab and
Alt+\`, the same as every other binding.

To use different keys, replace the defaults:

```
bind.Super+Tab=
bind.Alt+Tab=switch-windows
bind.Alt+Shift+Tab=switch-windows-previous
```

An empty binding takes a default away. `softcore msg switcher` says whether it is open, and
which window is selected.

## Displays

One line a display, by the name `softcore msg outputs` gives it:

```
output.DP-5=mode=2560x1440@59.951 scale=1.5 position=0,0 transform=normal vrr=fullscreen
output.HDMI-A-1=transform=90
output.eDP-1=off
```

`mode` is a resolution and, after `@`, a refresh rate (the nearest the display has is used);
`transform` is `normal`, `90`, `180`, `270`, or `flipped` with or without a turn
(`flipped-90`); `vrr` is `on`, `off` or `fullscreen` (see *Variable refresh rate*);
`tearing` is `on` or `off` (see *Tearing*); `hdr`, `icc` and `sdr-white` are about color
(see *HDR and color profiles*). Anything left out stays the display's own choice, and a later
line for the same display changes only what it names. A change applies as the
file is saved: a display whose mode changes switches to it in place, with its windows,
panels and workspaces where they were. One that is turned off or on is taken down and set
up again, and its workspaces come straight back to it. A display turned off
is still listed by `softcore msg outputs`, so it can be turned on again.

When a display goes away (unplugged, turned off, or a laptop's dock pulled out), its
workspaces, with every window on them, move to a display that is still there. Each workspace
remembers the display it belongs on by the display's make, model and serial number (or its
connector's name when it has no serial number), so it goes back when that display returns,
even on another connector, in the order it had and with the same one in view. Displays can
come back one at a time, any number of times. Workspaces made while a display was away stay
where they were made, and the focus stays on the window that had it. Floating windows that
wouldn't fit on the smaller display are moved onto it, and stand where they stood once back
home.

Closing a laptop's lid with another display connected turns the laptop's screen off, the same
as unplugging it: its workspaces move to another display, and come back when the lid opens.
With no other display, closing the lid leaves the screen alone, and suspending is logind's to
do. `lid_off_when_docked=false` turns this off.

Rivet Shell's Displays page and its window look settings write these lines, and the look's
own (`gaps`, `border`, `radius`, …), into `rivet-shell.settings` next to the settings file,
which includes it with one line at its end: `include=rivet-shell.settings`. What you write
after that line still wins.

### Turning displays off

`softcore msg action power-off-monitors` turns every display off and `power-on-monitors` turns
them back on; Rivet Shell's idle settings, swayidle and hypridle can run them. wlopm, wayvnc
and other tools can turn one display off or on (wlr-output-power-management). A display that's
off gets no picture at all (DPMS), so it can sleep, and keeps its place, workspaces and windows.
`softcore msg outputs` still lists it, with `power` saying `off`. Any key, pointer movement or
click turns every display back on. Nothing is drawn on a display while it's off, so programs on
it wait, and a capture of it waits until it's back. Some monitors look unplugged while they
sleep, so a display that's off stays off when it's unplugged and plugged in again, until
something turns it on.

## HDR and color profiles

```
output.DP-1=hdr=on sdr-white=240
output.eDP-1=icc=~/.local/share/icc/laptop-panel.icc
sdr_white=203
rule.films=app-id=mpv sdr-white=300
```

`hdr=on` shows a display in HDR (BT.2100 PQ), when the display and the GPU can. Windows that
aren't HDR look as they did, with their white at `sdr_white` nits (cd/m²): 203 unless you say
otherwise, the level BT.2408 suggests. A display's `sdr-white` sets it for that display, and a
window rule's `sdr-white` for those windows. `softcore msg outputs` says what each display's is
(`sdr_white_setting`). HDR video and games are shown as they ask, and
anything brighter than the display can go is rolled off gently to the peak the display
reports. A window with the whole display that draws in HDR still goes to the screen as it
is, so games keep direct scanout, and tearing where it's on.

HDR needs the GPU's driver to offer `Colorspace` and `HDR_OUTPUT_METADATA` for the display's
connector, the display to say it takes PQ, and 10-bit frames. When something is missing the
display stays SDR, and `softcore msg outputs` says why (`color.hdr_why`).

`icc=` gives a display its color profile, as DisplayCAL and ArgyllCMS make them. A name without a
folder is looked for in `~/.local/share/icc` and the system's color folders. The profile's
calibration curves and, for a matrix profile, its colors and tone curves go into the display
hardware's own color tables, so they apply to everything on the display, full-screen games
included, and cost nothing to draw. A GPU without a color matrix gets the curves without the
colors, and one with only the old gamma ramp gets them through that. `softcore msg outputs`
says how much of the profile is in use (`color.icc_applied`: `full`, `curves` or
`calibration`), or why none of it is (`color.icc_why`). A display showing HDR doesn't use its
profile. Softcore takes the profile off the display when it quits, or when you switch to another
TTY with Ctrl+Alt+F1 to F12 or `softcore msg action change-vt`, and puts it back when you switch
back. A switch made from outside Softcore, such as `chvt`, leaves the other TTY showing with the
profile still on, because Softcore no longer has the display by the time it hears of it. Tables
an earlier session left on a display are cleared as Softcore starts, so a display with no `icc=`
shows none.

Night light programs such as wlsunset and gammastep set a display's gamma ramp
(wlr-gamma-control). One program has a display at a time; a second is told no. The ramp goes
into the display hardware's tables with the color profile: the ramp first, as if the display
were a standard sRGB one, then the profile, with its calibration curves last. So a profiled
display warms up the same way an unprofiled one does, and stays calibrated while it does. A
display showing HDR takes no ramp, because a ramp made for SDR would bend HDR's brightness curve
instead of tinting it: the program is told the display can't, and one holding a ramp is told
so when the display switches to HDR. The ramp comes off when its program quits, and like the
profile, it comes off when Softcore quits or switches TTY and goes back on when you switch back.
`softcore msg outputs` says which program has a display's ramp and what white comes out as
(`gamma`). A display in memory (`--headless`) keeps a ramp so night light programs can be
tried, but shows it nowhere, just as a screenshot of a real display doesn't.

Programs say what their colors mean through the color-management protocol
(wp-color-management-v1): HDR, wide-gamut and linear pictures are turned into what each
display shows as they are drawn, and a program can ask what the display it's on wants.
Everything else is taken to be sRGB.

## Borders

A border is one color, or a gradient: give it a second color to run to
(`border_active_to` for the focused window, `border_inactive_to` for the others) and the
way it runs, `border_angle` in degrees (0 upwards, 90 to the right, 180 downwards). The
first color of each is still Rivet's unless the settings name one, so a gradient can start
from the accent of the day.

```
border=4
border_active_to=#00c8ff
border_angle=135
```

When the desktop's style is Retro (the `style=retro` line in `~/.config/rivet/look`, which
Rivet Shell's settings write), windows are drawn the way the Retro apps draw theirs: a 2 px
ink outline around the border, a hard shadow 6 px down and to the right in place of the soft
one, and Retro's 4 px corners unless `radius` names another. The ink takes a little of the
accent, so it changes with the desktop's colors. The focused window's border is still the
accent or its gradient, and the other windows' borders are ink unless `border_inactive`
names a color. `retro_outline=false` leaves out the ink outline and keeps the rest, which is
what Rivet Shell's Windows switch under Borders writes. `shadows=false` and a rule's
`border=off` or `shadow=off` turn these off too.

### Border styles and the light

Borders can have a little more going on. Each is off until it's set, and a plain border is
drawn just as before.

| `border_style` | The focused window's border |
| --- | --- |
| `solid` | One color, or a gradient when `border_active_to` names a second (the default). |
| `gradient` | Always a gradient: to `border_active_to`, or else to a color made from the first, a little further around the color wheel. |
| `turning` | That gradient, slowly turning around the window, once every 6 seconds. |
| `glow` | A soft glow of the border's colors around it. |
| `double` | The border and a thin second line a little way outside it. Looks best with `border` at 4 or more. |

`border_style_inactive` takes the same words for the other windows. A window rule's
`border-style` and `border-style-inactive` set them for windows it fits.

`border_sweep` sends a light around the focused window's border: `focus` sends it around once
as a window takes the focus, `loop` sends it round and round. A rule's `sweep` sets it for
windows it fits.

```
border=4
border_style=turning
border_style_inactive=solid
border_sweep=focus
rule.term=app-id=foot border-style=glow
```

A turning gradient and a looping light keep the display drawing, so they rest while the
computer is on battery, while a window is full screen, while the session is locked or the
displays are off, and after five minutes with no keys or pointer. Neither moves, and no light
runs, while `animations` is off or the desktop asks for less motion
(`gtk-enable-animations=false` in GTK's `settings.ini`). `animation_speed`
makes them faster or slower. Drawn in software (`SOFTCORE_SOFTWARE=1`, or a computer
without a GPU), borders stay plain.

## Floating windows

Dialogs, windows of a fixed size and Rivet Calc float over the columns (`rule.calc=app-id=rivet-calc tiled` puts Calc in a column); Mod+V floats any window, or puts
it back. A floating window starts in the middle at the size it chose, and from there:

- Mod and the left button moves it, Mod and the right button resizes it from the nearest
  corner. Its own title bar and edges work too, when it draws them.
- The keys that move and size columns do the same to it: Mod+Shift+arrows move it,
  Mod+Minus and Mod+Equal its width, Mod+Shift+Minus and Mod+Shift+Equal its height,
  Mod+C back to the middle, Mod+Ctrl+R back to the size it chooses itself.
- It stays where it was put, at the size it was given, through being put in a column and
  floated again. Enough of it always stays on the display to take hold of.
- Mod+Shift+Ctrl+Left and Right take it to the next display, as they do a column, and so
  does carrying it there with the pointer. It keeps its size and the focus, and sits as far
  across and down the new display as it was on the old one, all of it on screen.

A window shown from the scratchpad is a floating window, and all of this goes for it.

A dialog is a window its program opened over another (xdg_toplevel's parent), or another
program's window put over it: a portal's file chooser or sharing question opens over the app that
asked, through xdg-foreign (versions 1 and 2, so GTK 3, GTK 4 and Qt apps all work). It opens
with the focus, even over a full-screen window, which stays full screen with the dialog floating
on top. A modal dialog (xdg-dialog) keeps the keyboard
while it's open: focusing its parent focuses the dialog.

### Wobbly windows

`wobbly=subtle` makes a floating window you move with the pointer bend a little behind it:
the part you hold follows the pointer and the far side lags, then it settles back like
jelly when you stop or let go. `wobbly=bouncy` bends it further and takes longer to settle.
It's `off` until set. Its border, title bar and shadow bend with it. Nothing bends while
`animations` is off or the desktop asks for less motion, and drawn in software it moves
flat. Resizing, keys and windows in the columns never bend.

### Window effects

`open_effect`, `close_effect` and `minimize_effect` pick how a window opens, closes and is
put away in the scratchpad:

| Word | What it does |
| --- | --- |
| `default` | A quick fade as it grows or shrinks. |
| `fade` | A slower, softer fade. |
| `vaporize` | It breaks into specks that drift off. |
| `melt` | It melts into a puddle. |
| `burn` | An edge of fire eats across it and shows what's behind. |

Each takes about half a second. Opening plays the effect backwards, so a window that burns
away burns in, and a window shown again from the scratchpad plays its minimize effect
backwards. A full-screen or zoomed window always uses `default`, and so does every window
while `animations` is off, the desktop asks for less motion, or Softcore draws in software.
A window rule's `open-effect`, `close-effect` and `minimize-effect` set them for windows it
fits:

```
close_effect=vaporize
rule.term=app-id=foot close-effect=burn
```

### Snapping

With `snap=true` (the default), a floating window moved with the pointer lines its edges up
with the edges of the screen and of other floating windows when they come within a few
pixels, a gap away from a neighbor or flush with it. Carry it to an edge of the screen and a
mark shows where it will go: half the screen by the left or right edge, a quarter by a
corner, all of it at the top. Let go and it fills that part. Carried away again, it has its
own size back, and the Maximize button or a double click on its title bar puts it back where
it was before it snapped. Mod+F (`maximize-column`) does the same to a floating window
with the focus.

## Floating workspaces

Columns are the usual way, and floating is the other: `layout=floating` makes every
workspace float its windows, the way most desktops do. Each window opens at the size it
asks for in the middle of the screen, and stays where it is put. Scrolling stays the
default; the choice can be made for everything, for one display, or for one workspace:

```
# every workspace
layout=floating
# but this display's workspaces scroll
output.HDMI-A-1=layout=scrolling
# and so does this named workspace
workspace.mail=layout=floating
```

Mod+Ctrl+V (`toggle-workspace-floating`) turns the workspace in view to floating or back,
and `set-workspace-layout scrolling|floating|default` says which; `default` is as its
display does again. A workspace told this keeps it wherever it goes, until it is empty and
gone.

Turning a workspace to floating floats its windows where they stand, at the size they have,
so nothing jumps. Turning it back puts them in columns, left to right as they stood. A
window floated or put in a column on purpose (with Mod+V, by a rule, or a dialog) stays as
it is either way. On a workspace of floating windows only, the keys that move the focus go
to the nearest window that way.

`softcore msg workspaces` gives each workspace's `layout`, and `own_layout`: what it was
told, or null while it places windows as its display does. The event stream says when
either changes, so a panel can show a switch for it and flip it with
`softcore msg action toggle-workspace-floating`. Rivet Shell's Softcore item does this:
its popover picks columns, rows or floating for the workspace in view, and goes back to
the display's way with `default`.

## Title bars

`title_bars=floating` gives floating windows a title bar of Softcore's own, and `on` gives
every window one; `off` (the default) leaves the border as all there is. A bar shows the
window's name and three buttons: float it or put it back in a column, fill the screen with it
(a column as wide as the screen), and close it. Dragging the bar moves a floating window and
picks up a window in a column, as Mod and the left button do; a double click fills the
screen. A rule's `title-bar=on` or `off` decides for the windows it fits.

The bars are drawn in the Rivet look, with the border around bar and window together, so
they follow the desktop's colors and the wallpaper as the borders do. Each style carries its
own bars (Retro's beveled boxes, Modern's circles, Glass's see-through pill), and Rivet Shell's
Appearance, under Title bars, changes the button look, side and buttons, the title's place, the
height and how other windows' bars look, for Softcore and Rivet's apps alike. Each part can be
given a color of its own:

| Setting | What it does |
| --- | --- |
| `title_bar_height` | How tall a bar is, 16 to 64 pixels. Empty (the default): as tall as the Rivet look's. |
| `title_bar_active` | The focused window's bar. Empty: from the Rivet theme. |
| `title_bar_inactive` | The other windows' bars. Empty: from the Rivet theme. |
| `title_bar_text` | The name and the buttons. Empty: from the Rivet theme. |
| `title_bar_buttons` | `right` or `left`: the side of the bar the buttons sit on. `auto` (the default): where the Rivet look puts them. |

Programs are asked to leave their own title bars off, as before, so a window has one bar,
not two. Programs that draw theirs anyway (many GTK ones do) can be given `title-bar=off` by a
rule.

A bar shows the window's icon where the style asks for one (Retro and Aged Beige do), or where
App icon is set in Rivet Shell. It is the icon the window sends (xdg-toplevel-icon), else the
one in its app id's desktop entry.

## Motion, shadows and blur

Windows fade in a little small and grow into place, and fade out the same way; a window
that changes column, width or height slides and grows to its new place, and its neighbours
slide to make room. The strip and the workspaces slide as before. All of it moves on a
spring that goes a little past its place and settles back: the strip, a column changing
width, the workspaces, and the overview as it opens (it closes without going past the usual
size). `spring_strength` says how far past: `soft`, a touch; `medium` (the default), clearly;
or `bouncy`, well past and back and forth once or twice. Appearing windows grow with the same
strength. `spring=false` has them ease in without going past. `animation_speed` makes all of it
faster or slower (2 is twice as fast), and `animations=false` puts everything where it
belongs at once. The spring is worked out for the time each frame really took, so it moves
the same at 60 Hz, 144 Hz or past a dropped frame.

When the desktop asks for less motion (`gtk-enable-animations=false` in its GTK settings, as
Rivet Shell's panels also read it), nothing slides, grows or zooms: windows only fade in and
out.

When the wallpaper or the theme changes Softcore's colors, the borders, tab strips, title
bars, Softcore's own panels and the color behind everything fade to the new ones over 0.4
seconds instead of changing at once. Rivet Shell fades the wallpaper itself
(`wall_transition`, `wall_transition_ms` in its settings).

A window changing size on its way is never stretched: it is drawn as it is and cut off at
where it has got to. Growing shows more of it; shrinking wipes across how it looked before
it began. A program that is killed outright vanishes without fading: its last frame goes
with it.

Shadows have a size (larger is softer), an offset below the window, a strength and a
color: `shadow_size`, `shadow_offset`, `shadow_opacity`, `shadow_color`.

What shows through a window that isn't solid (a see-through terminal, an unfocused window
with `inactive_opacity` below 1) is blurred: `blur`, and `blur_strength` from 1 to 10.
Behind a window that is the wallpaper, which is all a tiled window has behind it, so its
blur is made once and kept until the wallpaper changes. A floating window shows the blurred
wallpaper too, not the windows under it.

Shell surfaces get blur behind them when they ask for it (ext-background-effect, with the
part of themselves they want it behind), or when `blur_layers` names them. Behind those
everything is blurred, windows included, and made again only when something under them
changed. A surface named in `blur_layers` is blurred behind all of its rectangle, so name
only ones that fill theirs: none are named by default, since Rivet Shell's panel and dock
are see-through around their bars and a blurred band would cover the windows under them.

A window can ask for blur behind part of itself only (ext-background-effect); then it gets
none anywhere else. A window that doesn't ask is blurred behind all of it. The blur behind a
window has the window's round corners. Drawing in software, the blur comes from a picture at
half the size, which costs about a quarter as much and looks almost the same.

Under Rivet's Glass style (`style=glass` in `~/.config/rivet/look`), the blur's strength comes
from Glass's Blur setting (the `glass=` line there) instead of `blur_strength`, and shell
surfaces that ask for blur get it even with `blur` off. What shows through is also kept within
a band of lightness, half bright at most under dark glass and three quarters at least under
light glass, with its colors made a little richer (more with the Wallpaper tint), so text on glass
reads over any wallpaper. A high-contrast theme, or Reduce transparency (`reduce=on` in the `glass=` line),
turns Glass back to solid surfaces and stops limiting the lightness. What Softcore starts
gets `RIVET_GLASS_BAND=1`, which tells Rivet's apps their glass may be more see-through.

## Screenshots

Print, or Mod+S (`screenshot`), dims the screen and waits to be told what the picture is of.
Drag out an area with the pointer, or click a window for an area that is exactly that
window, then press Enter. With nothing chosen, Enter takes the whole display.

A row at the foot of the screen names the keys that finish it (save, copy, edit where the
program for that is installed, cancel) and gives the size of the area chosen.

| Key | What it does |
| --- | --- |
| Enter, Space | Saves the picture and puts it on the clipboard. |
| Ctrl+C | Puts it on the clipboard without saving. |
| E | Saves it and opens it in Rivet Snip, to clip and mark up. |
| S | The whole display the pointer is on, at once. |
| W | The window under the pointer (or the focused one), at once, without its border. |
| P | Whether the pointer is in the picture. It is left out unless asked for. |
| Escape, another button | Stops without a picture. |

Softcore draws this itself, so it works over an open menu or a full-screen window, the
windows hear nothing from the pointer or the keys meanwhile, and none of it is in the
picture. Ctrl+Print (`screenshot-screen`) and Alt+Print (`screenshot-window`) take the
display and the focused window without asking.

A picture is saved as `Screenshot from 2026-11-23 10-22-33.png` in `Pictures/Screenshots`,
or in the folder `screenshot_dir` names, and a notification says where (through
`notify-send`). `screenshot-screen FILE` and `softcore msg screenshot FILE` save to that
file and do nothing else, for scripts. The PNG is made away from the desktop, which never
waits for it, so the file appears a moment after the command returns; it is written under
another name first, so a script that waits for it never reads half a picture.

`screenshot_edit` is the program E opens the picture in, with the file added to the end of
it: `rivet-snip --replace` unless you say otherwise (`swappy -f`, say), and empty for none.
What is saved there replaces the screenshot.
Where that program isn't installed, E does nothing.

## Zoom

The magnifier draws the whole screen larger: windows, the shell and the cursor. Mod+Alt+8
turns it on and off (back to the last level), and Mod+Alt+= and Mod+Alt+- zoom in and out by
`zoom_step` (0.5), up to `zoom_max` (8 times). Only what is drawn changes: the pointer moves
and clicks where it would unzoomed, so it crosses the screen as fast as ever.

`zoom_follows` says what the view follows. `pointer`: the view is pushed along as the pointer
nears its edge. `focus`: it jumps to a window as it takes the focus (one clicked doesn't move
it). `both`, the default: whichever moved last. With animations off, or the desktop asking for
less motion, a change of level jumps instead of easing.

`softcore msg zoom in|out|off|toggle|set N` does the same from a script, and Rivet Shell's
`rivet-shell msg zoom` forwards to it. The level applies to every display, each with its own
view. A touchscreen or a pen still lands where it would unzoomed.

## Talking to it

```sh
softcore msg windows            # also: outputs, workspaces, layers, focused-window, focused-output
softcore msg -j workspaces      # as one line of JSON
softcore msg workspace-homes    # each workspace's display, and the display it belongs on
softcore msg keyboard-layouts   # the keyboard's layouts by name, and which is in use
softcore msg keyboard-layout next   # switch layout: next, prev, or its number from 0
softcore msg lid                # whether the lid is closed, and the laptop's screen is on
softcore msg action focus-workspace 2
softcore msg action close-window --id 4
softcore msg screenshot shot.png
softcore msg zoom set 2        # also: zoom in, out, off, toggle; plain zoom says where it is
softcore msg event-stream       # a line whenever workspaces, windows or the focus change
softcore msg session            # the last session's windows; also: session save, restore, forget
```

The socket is `$SOFTCORE_SOCKET`, set for everything Softcore starts. A request is one line, a
JSON array of words; the answer is `{"ok": …}` or `{"error": "…"}`.

With `--headless`, `softcore msg debug plug NAME WIDTHxHEIGHT [MAKE MODEL SERIAL]`, `debug
unplug NAME` and `debug lid closed|open` plug displays in memory in and out, and close the lid,
to try what they do; `debug pointer X Y` puts the pointer there.

`windows` says which window a dialog is over (`parent_id`), the window's `tag`, and
whether it rang the bell without the focus (`is_urgent`).

`windows` says where each window shown now is in `on_screen`: its display, and its place and
size in that display's pixels, as in a screenshot of it (`null` when it isn't shown). A script
that clicks through a virtual pointer can aim with it: the pointer's places are on the display
it was made for, or else on the one the pointer is on.

## Sharing the screen

An app in a call, or a recorder, can share a display or one window:

1. The app asks xdg-desktop-portal, which asks Softcore's own service (`softcore portal`).
2. Softcore shows its picker: a card for each display and window with a small live picture,
   in the Rivet look. Arrows and Enter, or a click, choose; Esc says no. Softcore draws the
   picker itself, so no program can cover it, imitate it or answer it for you.
3. Softcore starts a PipeWire stream of what was chosen and the app reads it. A shared
   window keeps being shared when it scrolls out of view or is on another workspace, and
   the stream follows it when it is resized.
4. The stream ends when the app ends it, when the window closes, or when whoever asked goes
   away for any reason. Nothing is left sharing by accident.

The same without an app, which is also how to check it:

```sh
softcore msg pick-cast                         # shows the picker, prints the choice
softcore msg cast start output DP-5 --cursor   # prints the PipeWire node; shares until stopped (Ctrl+C)
softcore msg cast start window 4
softcore msg casts                             # what is being shared now
gst-launch-1.0 pipewiresrc path=NODE stream-properties="props,media.type=Video" ! videoconvert ! autovideosink
```

`pipewiresrc` has to be told it reads video (`media.type=Video`): WirePlumber links a reader
only to a stream of the same kind, and says "target not found" otherwise. Apps that share
through the portal say so themselves.

Programs that capture the screen directly (`grim`, and screenshots from a shell) work too,
through ext-image-copy-capture.

For apps to reach it, and the desktop's file picker, a few files from `data/` have to be
in place; [Installing](#installing) puts them there.

The target is what makes the session one to systemd. On displays of its own Softcore tells
D-Bus and systemd where it is and starts `softcore-session.target`, which brings up
`graphical-session.target`: xdg-desktop-portal won't start without that, and nor will
anything else that waits for a graphical session. Softcore stops the target as it leaves.
Without the files Softcore still runs, and apps that ask the portal for a file picker or
the screen get no answer.

On displays of its own Softcore runs `softcore portal` itself; in a window, `--portal` does.

## What apps that aren't Rivet's get

`softcore portal` answers these of xdg-desktop-portal's questions itself, so GTK, libadwaita,
Qt, Firefox, Chromium and Electron apps fit in without settings of their own:

- **Dark or light, the accent and the contrast** (`org.freedesktop.appearance` through the
  Settings portal). They come from where Rivet's apps and Softcore's panels take theirs:
  dark or light is Softcore's `theme` setting, and with `system` the desktop's GTK settings
  (`gtk-application-prefer-dark-theme`; dark when they don't say, as in Rivet). The accent is
  the desktop's colors when they are followed (`~/.config/rivet/colors.css`, then the GTK
  color files), else the `accent` setting. The contrast is high when the GTK theme is a
  high-contrast one. Softcore looks again every two seconds and tells apps what changed, so
  a new wallpaper or light for dark recolors running apps at once. GNOME's own keys (the
  font, the cursor, the clock, the icon theme and the title bar buttons) come from your
  settings too.
- **Screenshots** (the Screenshot portal). An app that lets you choose gets Softcore's own
  chooser: drag out an area, click a window, or press Enter for the whole display; S and W
  take the display or the window under the pointer; Esc says no. An app that asks for the
  screen without a choice gets the focused display, after xdg-desktop-portal has asked you
  once whether that app may. Either way the picture is saved where your own screenshots go
  (`screenshot_dir`), and the app is told where; nothing goes on the clipboard.
- **Picking a color** (the Screenshot portal's PickColor). The screen stays as it is, a note
  says to click, and the app gets the color of the pixel clicked. Esc says no.

- **Keeping the screen awake** (the Inhibit portal), for a video playing or a call in a
  window that isn't in front. Softcore holds idle off while the app asks, as it does for a
  window that asks through Wayland, so Rivet Shell neither dims nor locks. An app that asks
  to keep the computer from suspending gets a logind lock (`systemd-inhibit --list` shows
  it). Asking to stop logging out or switching user does nothing: Softcore only leaves when
  you tell it to.
- **Shortcuts that work in any window** (the GlobalShortcuts portal), such as push to talk.
  Each shortcut gets the keys its app suggests, unless a binding of Softcore's or another
  app's shortcut already has them; Softcore's bindings always come first. A shortcut without
  keys gets them from a binding: `bind.Ctrl+Alt+M=app-shortcut org.example.App mute`, with
  the app's id (a Flatpak's, or the name of its `.desktop` file) and the shortcut's. The app
  hears when the keys go down and when they come up.
- **Setting the wallpaper** (the Wallpaper portal). xdg-desktop-portal asks you first whether
  the app may; Softcore then hands the picture to Rivet Shell (`rivet-shell msg wallpaper`),
  which shows it and makes the desktop's colors from it. Without Rivet Shell running the app
  is told it couldn't be done. A lock screen picture alone is refused: Rivet's lock screen
  is a program of your choosing.

The same without an app:

```sh
softcore msg pick-screenshot ~/shot.png        # the chooser; prints the file once it is saved
softcore msg pick-screenshot --now ~/shot.png  # the focused display, at once
softcore msg pick-color                        # prints the color clicked, as [r, g, b]
softcore msg inhibit-idle                      # keeps the screen awake until Ctrl+C
```

### Which backend answers what

Every interface xdg-desktop-portal has is named in `softcore-portals.conf`, and each goes to
Softcore, Rivet Shell, Rivet Files or Rivet Lockbox. Only the keyring (Secret) falls back to
GNOME Keyring or oo7, where Lockbox isn't installed. [The desktop portal](../../../docs/portal.md) is the
one reference: who answers what, the ones left out on purpose and why, what each kind of app
gets, and how to check it.

A stream gets a frame when what it shows changes, at most 30 a second, and one a second
when nothing does. Frames are copied from the GPU into the stream's memory once, which is
simple and works everywhere, and still costs more than it should on a 4K display: handing
the GPU's own buffers to PipeWire is the next step there.

## X11 programs

Programs written for X11 open through
[xwayland-satellite](https://github.com/Supreeeme/xwayland-satellite), which has to be
installed (0.7 or later) along with Xwayland. Softcore takes an X11 display number when it
starts and gives it to what it runs as `DISPLAY`; satellite itself is started when the first
X11 program asks, and again if it ever stops. Each X11 window then arrives as an ordinary
window, so tiling, tabs, full screen and the rest treat it like any other.

`xwayland=false` turns it off; without satellite installed Softcore says so in its log and
carries on. Either is read when Softcore starts, not while it runs.

X11 programs only know about each other: one of them can't read the keys typed into a
Wayland window or take a picture of the screen the X11 way, and its main windows go where
Softcore puts them, not where it asks.

## Touchpads, touchscreens, pens and input methods

- **Three fingers on a touchpad** move what is in view: along the strip the windows scroll
  with them, and across it the workspaces do. Letting go leaves the nearest column, or
  workspace, in place. **Four fingers** up open the overview, and down close it. Swipes of
  two fingers, pinches and holds go to the program under the pointer.
- **A touchscreen** works as the program expects, and a finger put down gives the keyboard
  to what it lands on.
- **A drawing tablet's pen** moves the pointer and reaches the program as a pen, with its
  pressure, tilt and buttons.
- **A program may lock the pointer** in place and read how the mouse moves (games), or keep
  it inside its window.
- **Input methods** (fcitx5, ibus) can take what is typed and give text back, and their list
  of candidates is drawn by the text.

Of these only the pointer lock and fence can be checked without the hardware, and were; the
rest is written against the layout's own tests and waits for a run on a real machine (see
*What isn't built yet*). A touchscreen or tablet is taken to belong to the laptop's own
display, or the first one.

## What clients get

xdg-shell with server-side decorations, layer-shell, session lock, the clipboard, primary
selection and data-control (ext and wlr), drag and drop, idle notify and idle inhibit, xdg-activation,
foreign-toplevel-list and wlr-foreign-toplevel-management, ext-workspace (see below), display
configuration (wlr-output-management), night light (wlr-gamma-control), turning displays off
and on (wlr-output-power-management), screen capture (ext-image-copy-capture, of displays and of
windows, and wlr-screencopy, of displays, into shared memory or, when drawing on a GPU, a dmabuf),
virtual keyboards and pointers, pointer constraints and relative pointer, pointer gestures,
tablet, text-input and input-method, blur behind a surface (ext-background-effect), fractional scale, viewporter,
cursor-shape, security-context (see *Sandboxed apps*), single-pixel buffers, buffers straight from the GPU (linux-dmabuf) with explicit
sync (linux-drm-syncobj), presentation-time, fifo and commit-timing, content-type, tearing-control,
keyboard-shortcuts-inhibit, alpha-modifier, xdg-foreign (v1 and v2), xdg-dialog, xdg-toplevel-tag,
xdg-system-bell, wl_fixes, DRM leasing on displays of its own (see below) and color management
(wp-color-management-v1, parametric image descriptions; ICC files from programs aren't taken).

A window that rings the bell (xdg-system-bell) without the focus is urgent until it gets it:
`is_urgent` in `softcore msg windows` and `workspaces`, and its workspace's urgent state in
ext-workspace, which bars show.

A VR headset says it isn't for the desktop (its connector's `non-desktop`). Softcore leaves it
out of the displays and offers it through wp-drm-lease instead, so SteamVR and Monado take it
and drive it themselves: the connector, a free CRTC and its main plane, until they let it go or
quit. Switching to another TTY ends a lease.

A bar or dock that isn't Rivet's can list and switch workspaces through ext-workspace-v1.
Each display is a group, and its workspaces are named by their place in the stack (1, 2, …),
the empty last one included. A client can ask for a workspace to be shown; making, removing
and moving workspaces aren't offered, as Softcore makes and drops them itself.

A taskbar lists the open windows through wlr-foreign-toplevel-management, and can focus, close,
fullscreen and maximize them. Minimizing puts a window in the scratchpad; bringing it back shows
it floating on the workspace in view.

wlr-randr, kanshi and other display tools see every display, on or off, and can change its mode,
position, rotation, scale and variable refresh rate. What they apply lasts until Softcore stops,
and is kept when the settings file is read again, but is never written to it. Only what the tool
changed is kept: the display's other settings in the file (`icc`, `hdr`, `sdr-white`, `tearing`,
`scroll`, `layout`) still change as soon as the file does. A mode the display
doesn't have, or a configuration that would turn every display off, is refused.

`docs/softcore-compat.md` in the repository lists the standalone tools that were
checked (bars, launchers, lockers, idle daemons, screenshots, recording, clipboard managers,
display tools) and how they did.

## Freezing apps in the background

`freeze_background=true` (off by default) pauses an app once none of its windows has been in sight for
`freeze_after` seconds (120 by default), so a browser or a chat app on another workspace
stops using the processor and the battery. It wakes the moment one of its windows shows,
takes the focus, is picked in the window switcher or is shared. With the setting off, a
window rule's `freeze=on` freezes just the apps it fits; with it on, `freeze=off` keeps an
app running:

```
freeze_background=true
freeze_after=300
rule.chat=app-id=*discord* freeze=off
```

Whatever the rules say, an app keeps running while:

- it plays or records sound, or reads a shared screen (a PipeWire stream of its that is
  running, asked of `pw-dump`; without `pw-dump` nothing is frozen);
- it is a media player (mpv, VLC, Rivet Cinema, Celluloid, Spotify, OBS and the like), or one
  of its windows has the whole screen or says it shows a video or a game;
- it is busy: since the last look it used more than 3% of a processor, or read or wrote more
  than 256 KiB a second (a download, a build in a terminal);
- it is part of the desktop: Rivet Shell and anything with a panel, the lock screen,
  Xwayland's bridge (so X11 apps are never frozen), the portals, PipeWire and Softcore
  itself.

A Flatpak is frozen whole by the cgroup freezer, sandbox and all. So is an app in a systemd
scope or service of its own (one started with `systemd-run --user --scope`), but only while
that unit holds nothing but the app's process and what it started. A launcher's scope can
also hold the shell that started the app, a job in the background, or a tray app that opened
the window, and freezing the scope would pause those too. In that case, and for any other app,
Softcore stops the app's own process and what it started with SIGSTOP, leaving out other apps
and the desktop.
A frozen app can't answer anything, so a notification it sent can't be acted on until one
of its windows shows. `softcore msg windows` says which are frozen (`is_frozen`). Softcore
wakes every app as it leaves, and a Softcore started after one that crashed wakes what that
one left frozen.

## Your windows after a login

Softcore writes down which windows are open and where each stands: its app, its display, its
workspace, its column and row with the column's width and tabs, or where it floats and at
what size. It does so every three minutes and as it leaves (a logout, a shutdown, the leave
key), in `~/.local/state/softcore/session`. Windows that went in the three seconds before it
was told to leave still count, since a shutdown ends the apps and Softcore together.

The next time Softcore starts, `session_restore` says what becomes of them:

```
session_restore=ask      # a notification asks: Restore, or Not Now (the default)
session_restore=always   # the apps start again without asking
session_restore=off      # nothing is written down or put back
```

In Rivet Shell's Settings it is **Reopen windows when you log in**, on the Softcore page's
Session card.

- **The apps start again**, each once for every program it was: a browser with three windows
  is started once, two terminals twice. An app is started through its desktop entry (the one
  named for its app id, else one whose `StartupWMClass` it is), and one without an entry by
  the command line it had. Apps the settings' `spawn=` lines or autostart have opened already
  aren't started a second time.
- **Each new window goes back** to the place of the kept window it matches: one of its app
  with the same title when there is one, else the next of its app in the order they were
  opened. Workspaces come back in the order they had, columns in theirs, tabs as tabs, a
  floating window where it floated. A display that isn't connected hands its windows to the
  one that is. The window that had the focus has it again. A kept place wins over a window
  rule's `output=`, `workspace=` and `width=`; a rule's scratchpad still gets its window.
- **It gives up** a minute after the apps are started: a window that hasn't opened by then
  opens like any other when it does. The windows are then written down as they are, so an app
  that showed nothing, or crashed as it started, isn't in the next session and is never
  started twice. If Softcore itself stops while the apps are starting, the next login asks,
  even with `always`.
- **The question waits** for Rivet Shell (or whatever shows notifications) to start, and stays
  until it is answered. Windows opened meanwhile already take their kept places. After five
  minutes unanswered they stop doing so; Restore still starts what is missing.

What a window had in it is the app's to bring back. Softcore starts the apps with
`RIVET_SESSION_RESTORE=1`, and Rivet's apps that keep what they had open
(`rivet_xdg::session`) open it again: Rivet Files its tabs' folders, Rivet Edit its folder and
files. Browsers and editors with a session of their own do as they are set to.

```sh
softcore msg session            # the file, the setting, and the windows still waited for
softcore msg session save       # write the windows down now
softcore msg session restore    # start the kept apps, as Restore does
softcore msg session forget     # stop waiting for windows, as Not Now does
```

A Softcore in a window of another desktop, or with `--headless`, keeps no session unless
`SOFTCORE_SESSION` names a file for it. X11 programs are started through their desktop
entries only, since their windows all come through one program. Windows put away in a named
scratchpad go back by that scratchpad's rule. xdg-session-management, by which an app would
ask for its own windows' places, isn't offered yet (see below).

## What starts when you sign in

Softcore runs the desktop's autostart entries: the `.desktop` files in `~/.config/autostart`, which
take the place of same-named ones in `/etc/xdg/autostart`, leaving out the ones marked `Hidden=true`, the ones whose
`OnlyShowIn` or `NotShowIn` rules out the names in `XDG_CURRENT_DESKTOP` (`softcore`, or
`Rivetsoft` and `softcore` in the Rivetsoft desktop; matched exactly, as systemd does, so
`Rivetsoft` and `rivetsoft` differ), and the ones whose `TryExec` program isn't installed. Rivet Shell lists them on Settings' Startup Apps page.

With systemd, `softcore-session.target` wants `xdg-desktop-autostart.target`, so each entry is a
user service of its own, with its output in the journal (`journalctl --user -u 'app-*@autostart*'`),
and it stops when you log out. systemd doesn't read `X-GNOME-Autostart-enabled=false`, so Softcore
holds those entries' services back itself. Without systemd, Softcore starts the entries itself. Softcore
running in a window on another desktop starts none, and neither does the login screen.

A program started by both a `spawn=` line and an autostart entry runs twice, unless it allows only
one copy of itself.

## Sandboxed apps

Recent versions of Flatpak, and other sandboxes that support it, give each app a Wayland
socket of its own, made through wp-security-context-v1. Every client that comes in through one is sandboxed, and is never
offered the protocols that would let it reach past its own windows:

| Not offered to sandboxed apps | Because it |
| --- | --- |
| layer-shell | draws above every window and can take every key |
| session lock | locks the screen, and could fake the lock screen |
| data-control (wlr and ext) | reads and sets the clipboard without the focus |
| virtual keyboard, virtual pointer | types and clicks in other windows |
| input-method | sees every key typed into a text field |
| foreign-toplevel-list | lists every window's title and app |
| ext-image-copy-capture and its sources | copies the screen and other windows |
| ext-workspace | lists and switches workspaces |
| wlr-foreign-toplevel-management | lists every window, and focuses, closes or fullscreens it |
| wlr-output-management | changes every display's mode, place and scale, or turns it off |
| wlr-screencopy | copies the screen |
| wlr-gamma-control | tints or darkens every display, and could make it unreadable |
| wlr-output-power-management | turns displays off |
| drm-lease | takes a display (a VR headset) from Softcore and drives it directly |
| security-context | would let an app make itself a socket outside its sandbox |

Everything else an app needs is there: windows, input while it has the focus, copy and paste
and drag and drop, GPU buffers, idle inhibit, xdg-activation, pointer constraints and
relative pointer for games, fifo and commit-timing, text-input, tablets, keyboard-shortcuts-inhibit,
and xdg-foreign, so a portal's dialog opens over a Flatpak app's window. Screenshots
and screen sharing go through the portal, where you pick what the app gets or are asked first. `softcore msg windows` names a
sandboxed window's sandbox (`sandbox`). The list is kept in `src/sandbox.rs`, and its check
fails when a new global isn't on one side or the other.

## What isn't built yet

- **Not yet checked on hardware.** Touchscreens, pens and tablets; three- and four-finger
  gestures; input methods; machines with more than one GPU; HDR displays; ICC profiles on calibrated panels; leasing a VR headset; a night light's ramp on a real display's gamma table; displays really going dark and waking. They are written and none has
  met a real device yet. A touchscreen or tablet can't be given a display of its own choosing.
- Sharing more than one thing in one request, and remembering a choice.
- Behind a shell surface, blur doesn't follow its round corners; it fills each rectangle the
  surface asks for.
- Animations for floating windows, which jump, as a floating window going to full screen does.
- In a rule, patterns are `*` only (no regular expressions), and there is nothing yet for
  keeping a window out of screen sharing. Titles on the tabs: the strip shows how many there are and
  which is showing, not what they are. In the overview, dragging a window to
  another workspace, and a corner of the screen that opens it.
  A dialog opens in the
  middle of the screen, not centered on its parent. text-input v1 (only older Chromium and Electron, before
  they took up text-input v3) and wlr-export-dmabuf (replaced by screencopy and
  ext-image-copy-capture) aren't offered. A window carried by the pointer can't be
  taken to a workspace out of view, or let go of as a floating window.
- xdg-session-management: windows go back by app id, title and order, not by an id the app
  keeps. An app that opens its windows in another order than it had them, with other titles,
  can have two of them change places. Full screen isn't put back.
- Round corners for windows shown in HDR or another color space: they keep square corners.
  With `border=0` every window is square.

## Checks

```sh
cargo test -p softcore -p softcore-settings   # the layout's rules and slides, the settings file both ways, the bindings
cargo test -p softcore --test session_restore -- --ignored   # a session kept, Softcore started again, the windows back in their columns
softcore --headless --size 1600x900 --spawn rivet-terminal &
softcore --headless --size 1280x800,1024x768 &  # two displays side by side, for moves between them
SOFTCORE_SOFTWARE=1 softcore --headless &      # drawn in software, as where there is no GPU
softcore msg screenshot /tmp/softcore.png     # with SOFTCORE_SOCKET from its first lines
wtype -M alt -k Return -m alt                 # keys, with WAYLAND_DISPLAY from its first lines
wtype -M logo -k Tab -s 500 -m logo           # Super+Tab, held, then released
wlrctl pointer click left                     # and the pointer
```

## Licence

[MIT](../LICENSE-MIT) or [Apache-2.0](../LICENSE-APACHE), at your option, like the Rivet apps.
