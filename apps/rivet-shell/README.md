# <img src="data/rivet-shell.svg" width="40" alt=""> Rivet Shell

<!-- copy:lead -->
**Pick a wallpaper and your entire desktop adapts.** A panel, dock, launcher, quick settings, notifications, widgets and a lock screen, all in colors made from your wallpaper. Runs on Softcore, niri, Hyprland or Sway.
<!-- /copy:lead -->

It needs a compositor with layer-shell, such as niri, Hyprland, Sway or Softcore. **Alpha**: its releases are pre-releases. Install it with
Rivet Manager, or download it from the [releases page](https://rivetsoft.org/releases/?app=shell).

![Rivet Shell: the panel, widgets and dock over a wallpaper](../../docs/screenshots/shell-wide.jpg)

- **Panel**: a launcher button, workspaces (Softcore, niri, Hyprland, Sway, mango), the focused window's title,
  the clock (click for a calendar), what's playing (click for the player: cover, progress,
  controls and a visualizer), volume and brightness
  (scroll to change), network, battery (click for its charge, time left and power mode),
  notifications, quick settings and a power menu (lock,
  suspend, log out, restart, shut down; the last three ask first). Floating or edge to edge, at
  the top or the bottom.
- **Panels**: as many as you like, each along the top or bottom of every screen or of one,
  floating or edge to edge. Each has three zones (left, center, right) and you choose which
  items go in each and in what order (Settings, Panels). Items are named by id, ready for
  plugins (`plugin:NAME`) later.
- **Sub panels**: a panel kept rolled up under another until you ask for it, for the things
  you want close by but not always in view. Open one with its button on a panel, a key
  (`rivet-shell msg subpanel NAME`) or by pausing the pointer just past the panel. It
  rolls back up a few seconds after you leave it, or stays open until you close it, like a
  browser's bookmarks bar. A sub panel can be moved to another panel at any time.
- **Softcore item**: on Softcore only, a panel item for the workspace in view: columns, rows or
  floating windows (for this session; back to the display's layout with one click), Softcore's
  title bars and the gaps between windows, and the focused display's scale, resolution and
  refresh rate (a new resolution goes back after 15 seconds unless you keep it). It changes the
  same settings as the Softcore and Displays pages of Settings, so both always agree.
  `rivet-shell msg softcore` opens it from a key.
- **Overview**: a dashboard you can arrange, with tabs for media, the calendar, quick settings,
  the weather and the wallpaper. Turn it on for the clock on Settings' Desktop page, or open it
  with `rivet-shell msg overview`.
- **Quick settings**: volume and brightness sliders; Wi-Fi, Bluetooth, Night Light, Do Not
  Disturb, Keep Awake, power mode, microphone and dark style; what's playing with its buttons;
  and the notification history.
- **Night Light**: warmer colors by hand, between set times, or from sunset to sunrise at your
  place. It leaves a screen showing HDR alone, and all of them while wlsunset, gammastep,
  hyprsunset or redshift runs.
- **Notifications**: the shell is the desktop's notification service (cards in the corner, with
  the apps' buttons; urgent ones stay until closed), unless another one (mako, dunst) runs.
- **Password prompt**: when an app needs administrator rights (installing software, `pkexec`),
  the shell asks for the password in its own dialog, as the session's polkit agent, unless
  another agent is already running.
- **Clipboard history**: the text and pictures you copied lately, from the panel's Clipboard item,
  `@clip` in the launcher or `rivet-shell msg clipboard`. Choose one to copy it again; pin,
  remove or clear them. Passwords a password manager marks as secret are left out. Kept for the
  session, or across restarts if you choose (Settings, Clipboard).
- **Edit Image**: a screenshot's notification, and a picture in the clipboard history, open in
  [Rivet Snip](../rivet-snip) to crop and mark up (else Satty or Swappy; `picture_editor=` in the
  settings file names another). "After a screenshot" (Settings, Notifications) can open it there
  straight away.
- **On-screen display**: volume and brightness show as they change, from keys or anywhere else.
- **Dock**: pinned apps, then open apps that aren't pinned; a dot under the ones with windows
  open; right-click an icon to pin, unpin or move it. It can auto-hide (back when the pointer
  reaches the bottom edge) or smart-hide (shown while the workspace has no windows).
- **Launcher**: every installed app, searched as you type; arrows and Enter, or click. Type a sum
  (`12*(3+4)`) for its answer; Enter copies it. Right-click an app to hide it from the launcher.
- **Widgets** on the desktop: a clock, the system's readings, the weather, a calendar, the events
  coming up, what's playing and a grid of apps. Edit them from Settings: drag one to move it, drag
  its corner to resize it, and put it on every display or only one.
- **HUD**: a screen of the same widgets that opens over your windows, from a key or a corner of
  the screen. Type to narrow its apps.
- **Wallpaper and colors**: choose a picture in Settings; the shell shows it on every screen and
  runs [matugen](https://github.com/InioX/matugen) on it, so the desktop's colors (and every
  Rivetsoft app's, which follow matugen live) come from the picture.
- **Wallpaper item**: a panel item that shows the pictures in your wallpaper folder, with
  previous, random and next. Add it on Settings' Panels page.
- **Dynamic icons**: your apps' icons on matching tiles, with folders and file types drawn to
  match, in your colors. They become the icon theme for GTK, Qt and Rivetsoft apps. Turn them on
  from Settings' Appearance page.
- **Settings** (`rivet-shell settings`): wallpaper, colors, panels, dock, widgets and notifications, like the
  other apps' Preferences. Changes apply to the running shell at once.
  Simple, at its top right, folds groups of fine controls into a few named choices; Advanced
  shows every control.
  Under Softcore it has a page for the compositor's own settings and key bindings, which
  changes Softcore's settings file a line at a time and leaves what you wrote there alone.
- **Import / Export**: your panels, dock, widgets, launcher, look, wallpaper and plugins as one file to
  back up or import on another computer, or saved to and pulled down from Burrow Bubble (Settings,
  Import / Export). You see what a saved setup changes before applying it, and Undo puts your setup back.
  Screens, network and idle times stay with each computer ([what goes in](../../docs/shell-profiles.md)).

<table>
  <tr>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-overview.jpg" alt="The overview open on its dashboard: the clock, the weather, what's playing and the toggles"></td>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-wallpaper.jpg" alt="The wallpaper item's pop-up, with a grid of pictures and previous, random and next buttons"></td>
  </tr>
  <tr>
    <td align="center">The overview</td>
    <td align="center">The wallpaper item</td>
  </tr>
  <tr>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-desktop-page.png" alt="Settings' Desktop page, with the overview's switch and tabs"></td>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-dynamic-icons.png" alt="The Dynamic icons card on Settings' Appearance page, with choices of tile shape and finish"></td>
  </tr>
  <tr>
    <td align="center">The Desktop page</td>
    <td align="center">Dynamic icons</td>
  </tr>
  <tr>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-title-bars.png" alt="Settings' Title bars section, with Appearance's sections listed in the sidebar"></td>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-beige.jpg" alt="The panel, widgets and dock in Aged Beige"></td>
  </tr>
  <tr>
    <td align="center">Title bars</td>
    <td align="center">Aged Beige</td>
  </tr>
  <tr>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-start-menu.jpg" alt="The Start Menu, opened from the start of the panel: a search box, pinned apps, recent files and the power buttons"></td>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-power-dialog.jpg" alt="The power dialog in the middle of the screen: your picture and name beside Lock, Suspend, Log Out, Restart and Shut Down, each with a line and a letter key"></td>
  </tr>
  <tr>
    <td align="center">The Start Menu</td>
    <td align="center">The power dialog</td>
  </tr>
  <tr>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-osk.jpg" alt="The on-screen keyboard docked along the bottom of the screen"></td>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-accessibility.png" alt="Settings' Accessibility page, with High contrast, Text size, Reduce motion and the on-screen keyboard"></td>
  </tr>
  <tr>
    <td align="center">The on-screen keyboard</td>
    <td align="center">The Accessibility page</td>
  </tr>
  <tr>
    <td width="50%"><img width="100%" src="../../docs/screenshots/shell-network.png" alt="Settings' Network page, with a wired connection and Wi-Fi networks to join, forget or set up in Details"></td>
    <td width="50%"></td>
  </tr>
  <tr>
    <td align="center">The Network page</td>
    <td></td>
  </tr>
</table>

## Running it

```sh
cargo build --release -p rivet-shell
./target/release/rivet-shell                       # in your Wayland session
./target/release/rivet-shell settings              # the settings window
./target/release/rivet-shell msg launcher          # open (or close) the launcher
./target/release/rivet-shell msg control-center    # quick settings
./target/release/rivet-shell msg softcore          # the Softcore item's popover (Softcore only)
./target/release/rivet-shell msg hud               # open (or close) the HUD; hud edit arranges it
./target/release/rivet-shell msg overview          # open (or close) the overview
./target/release/rivet-shell msg volume up         # also down, mute; brightness up|down; media next…
./target/release/rivet-shell msg wallpaper random  # also next, previous, or a picture's path
./target/release/rivet-shell msg subpanel Shortcuts # open (or close) the sub panel with that name
./target/release/rivet-shell msg quit              # stop it
utilities/rivet-dev install shell                      # into ~/.local/bin and the app launcher
```

Start it with your session and bind a key to the launcher:

| Compositor | Start | Launcher key |
| --- | --- | --- |
| niri | `spawn-at-startup "rivet-shell"` | `Mod+Space { spawn "rivet-shell" "msg" "launcher"; }` |
| Hyprland 0.57 and later | In `~/.config/hypr/hyprland.lua`: `hl.on("hyprland.start", function() hl.exec_cmd("rivet-shell") end)` | `hl.bind("SUPER + SPACE", hl.dsp.exec_cmd("rivet-shell msg launcher"))` |
| Hyprland before 0.57 | In `hyprland.conf`: `exec-once = rivet-shell` | `bind = SUPER, SPACE, exec, rivet-shell msg launcher` |
| Sway | `exec rivet-shell` | `bindsym $mod+space exec rivet-shell msg launcher` |

Hyprland 0.57 ignores `hyprland.conf`. The line has to be in `hyprland.lua`, or the shell
never starts. Earlier Hyprland still uses `hyprland.conf`.

The lock screen can also be your login screen, as a greeter for greetd, over the wallpaper you
chose last. Run `sudo rivet-shell greeter --setup` once: it makes the shared folder each
person's shell leaves its wallpaper and look in, and prints the line for
`/etc/greetd/config.toml` (with cage). Rivet Shell leaves your wallpaper and look there whenever
they change. When [Rivet Greeter](../rivet-greeter/README.md), the same login screen as a program
of its own, is installed, `rivet-shell greeter` runs it instead.

Or run it as a systemd service, which starts it with the session and again if it stops by
accident. This works where the compositor starts systemd's graphical session (`niri-session`,
uwsm); take the shell's line out of the compositor's settings when you use it:

```sh
rivet-shell --install-service     # --remove-service takes it out again
```

It needs a compositor with the wlr layer-shell protocol (niri, Hyprland, Sway, river, labwc,
Wayfire, COSMIC; not GNOME). Volume uses `wpctl` (PipeWire), brightness logind (or `brightnessctl`
where logind can't set it), Wi-Fi
`nmcli`, Bluetooth `bluetoothctl`, music any MPRIS player (through `playerctl` when there's no session bus), power modes `powerprofilesctl`, power `loginctl` and `systemctl`; anything missing
simply doesn't show. Night Light needs nothing extra installed, just a compositor with
wlr-gamma-control (Softcore, niri, Hyprland, Sway). Stop another shell or bar
(Noctalia, Waybar…) first, or both will be on screen.

### On FreeBSD

Rivet Shell runs on FreeBSD 15 too (alpha). It needs a Wayland compositor with layer-shell (Sway
and niri both have FreeBSD packages) and a few packages of its own:

```sh
sudo pkg install wayland libxkbcommon unix-selfauth-helper
```

The lock screen checks your password through unix-selfauth-helper, as swaylock does on FreeBSD;
without it, there's no Lock. FreeBSD's own parts stand in for Linux's: the battery from ACPI, the
network from the system's interfaces (and the Wi-Fi network's name from `ifconfig`), the volume
from the base system's `mixer` when PipeWire's `wpctl` isn't installed (the sound popover's
device list needs `pactl`), and brightness from backlight(4). Suspend, Restart and Shut Down show
for members of the `operator` group, who may run `zzz` and `shutdown`. The Wi-Fi and Bluetooth
controls work through NetworkManager and BlueZ, which FreeBSD doesn't have, so they don't show,
and neither does Lock before the computer sleeps, which needs logind.

## AI tools

AI assistants can use Rivet Shell to see the volume, brightness, network, battery and what's
playing, and to read your notifications. They can also change the volume, brightness and wallpaper,
control what's playing, turn Do Not Disturb, Night Light and Keep Awake on or off, and lock the
screen. The command is `rivet-shell mcp`, a tool server that speaks MCP over standard input and
output. With Ask first on, which is the default, your AI app asks you before a change, and before it
reads notifications, which can show sign-in codes.

`rivet-shell mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Settings has a switch for each tool and for Ask first, and it copies the lines your AI
app's settings need.

## How it's made

It sits still when you do: while nothing on screen changes, it uses no CPU and no GPU. Each part
is a layer surface drawn with egui by Rivetsoft's own software renderer (`rivet_kit::soft`) into
shared memory, and painted again only when something moves (the clock each minute, a status,
a hover). Settings live in
`~/.config/rivet-shell/settings`.
