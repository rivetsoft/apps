<p>
  <img src="data/softcore.svg" width="88" alt="Softcore icon">
</p>

# Softcore

[![CI](https://github.com/rivetsoft/apps/actions/workflows/ci.yml/badge.svg)](https://github.com/rivetsoft/apps/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Platform: Linux, Wayland](https://img.shields.io/badge/platform-Linux%20%2F%20Wayland-informational)](#install)
![Status: early](https://img.shields.io/badge/status-early-yellow)

<!-- copy:lead -->
**Open way too many windows. Keep scrolling.** Windows sit in columns on a strip that runs off both sides of the screen, and you scroll through them, side to side or up and down. Workspaces for each display, tabs, floating windows, and an overview for when you lose track of them all.
<!-- /copy:lead -->

It is the compositor of the [Rivetsoft desktop](../../README.md), written in Rust on
[Smithay](https://github.com/Smithay/smithay), and lives in the Rivetsoft Apps repository beside
Rivet Shell and the apps.

The website and the docs are at [rivetsoft.org](https://rivetsoft.org/).

![Softcore with Rivet Files, Rivet Terminal over Rivet Notes, and Rivet Edit in three columns, the outer two cut off by the edges of the screen](../../docs/screenshots/softcore-strip.jpg)

Softcore works the way [niri](https://github.com/YaLTeR/niri) does, and is written from
scratch: if you know niri's actions and `niri msg`, you already know Softcore's.
**Early:** its releases are pre-releases.

## What it does

### Zip across the plane

- **A strip per workspace.** Open as many windows as you like; none of them shrinks the
  others. Columns can hold several windows, and be any width.
- **Workspaces per display,** with an empty one always last. Unplug a display and its
  workspaces move to another, then go back when it returns.
- **Tabs, floats and scratchpads.** A column can show its windows as tabs; any window can
  float; scratchpads with names come and go on a key.
- **Up and down too.** A workspace can scroll vertically, which suits a tall display.
- **Or float, like other desktops.** Any workspace, display or the whole desktop can float
  its windows instead of scrolling them. Windows snap to halves and quarters of the screen,
  and title bars of Softcore's own, in the Rivetsoft colors, can go on floating windows or on all
  of them.

![Rivet Files and Rivet Terminal with Aged Beige title bars that show each app's icon](../../docs/screenshots/softcore-title-bars.png)

![A column in Softcore shown as tabs, with a strip across its top](../../docs/screenshots/softcore-tabs.jpg)

### See it all at a glance

The overview draws every workspace of each display at once, at half size. Click a window or
a workspace to go there; the bindings all go on working while it is open.

Super+Tab switches windows the way Alt+Tab does on other desktops: a row of the windows on
this workspace, and releasing Super switches to the one you landed on. Alt+\` (above Tab on a
US keyboard) stays inside the app in front.

![The Softcore overview, with two workspaces drawn at half size over the wallpaper](../../docs/screenshots/softcore-overview.jpg)

### Bind anything to anything

- **One settings file** of plain `key=value` lines. Save it and
  Softcore reads it again.
- **Chords:** one key, then another. A panel shows what can come next, and H, J, K and L work
  in it.
- **A panel of every binding,** for the one you forgot.
- **Rules:** tell any window where to go, whether to float, and how see-through to be.

![A chord in Softcore: after Mod+G, a panel lists Terminal, Files, Edit, Notes and Internet with their keys](../../docs/screenshots/softcore-chords.jpg)

### Yes, everyone can see your screen

- **Screen sharing is built in.** Every display and window gets a card with a live preview;
  share a window and the stream stays with it, even off screen.
- **Screenshots too.** Print or Mod+S, then drag out an area, click a window or take the lot.
  It is saved and put on the clipboard, and E opens it in
  [Rivet Snip](https://github.com/rivetsoft/apps/tree/main/apps/rivet-snip) to mark up.

![Softcore's screen sharing picker, with a card for the display and for each window](../../docs/screenshots/softcore-picker.jpg)

### More

| | |
| --- | --- |
| ![The Softcore keys panel, listing every binding in two columns](../../docs/screenshots/softcore-keys.jpg) | ![A Softcore workspace scrolling up and down, with Rivet Edit above Rivet Terminal](../../docs/screenshots/softcore-vertical.jpg) |
| **Every binding**, on one panel. | **Up and down**: rows one under the other. |

Also: blur behind see-through windows and panels, shadows, animations, touchpad gestures,
X11 programs through Xwayland, a lock screen protocol, and `softcore msg` with an event stream
for scripts and shells.

## Made for Rivetsoft

Softcore and [Rivet Shell](../rivet-shell/README.md) were
made for each other, and each works without the other.

- **Dressed to match.** Borders and Softcore's own panels wear the desktop's colors, and
  change when the desktop does.
- **Rivet Shell on top.** Its panels, dock and launcher know Softcore's workspaces, window
  titles and displays, and its Settings has a page for Softcore.
- **Shared pieces.** Anything Softcore draws itself goes through the shared crates of Rivetsoft's apps
  (`rivet-look`, `rivet-kit`, `rivet-xdg`), built from the same checkout. In the Retro style
  its window borders take the apps' ink outline and hard shadow.
- **The login screen too.** `softcore --greeter rivet-greeter` shows
  [Rivet Greeter](../rivet-greeter/README.md) for greetd
  and nothing else, and leaves when someone signs in.
- **Any other shell works.** Panels, docks and launchers that use the layer-shell protocol
  run under Softcore as they do under niri or Sway, and so do the usual standalone tools:
  waybar with its workspaces and taskbar, swaylock and hyprlock, swayidle, mako, grim,
  wf-recorder, cliphist, wlr-randr and kanshi. The full list is in
  [softcore-compat.md](../../docs/softcore-compat.md).

## Install

[Rivet Manager](../rivet-manager/README.md) and [rivet-tui](../rivet-tui/README.md) install
Softcore as part of the Rivetsoft desktop, and put Rivetsoft on the login screen. To run
Softcore on its own, listed as Softcore, download `softcore-VERSION-x86_64-linux.tar.gz` from
[Softcore's releases](https://rivetsoft.org/releases/?app=softcore), then:

```sh
tar xzf softcore-VERSION-x86_64-linux.tar.gz
cd softcore-VERSION-x86_64-linux
./install.sh               # asks for your password, then installs Softcore
./install.sh --uninstall   # takes it all away again
```

That installs it for everyone on the machine, and puts Softcore in your login manager's list
of sessions from the next time you log out. It needs glibc 2.39 or newer (Ubuntu 24.04, Fedora
40, Debian 13) and the libraries a Wayland desktop usually has: libseat, libinput, libgbm, EGL,
libxkbcommon and PipeWire.

On Arch Linux, it's the `softcore` package in Rivetsoft's pacman repository
([Rivetsoft on Arch Linux](../../docs/arch.md)), with its login screen entry in
`softcore-session`: `sudo pacman -S softcore-session rivet-shell`. The whole desktop,
`rivet-desktop`, lists Rivetsoft instead
([the manual](docs/manual.md#softcore-in-the-rivetsoft-desktop)).

To build it from source instead, you need Rust 1.95 or newer, clang (libclang, for the PipeWire
bindings) and the same libraries with their headers, with libdrm, Wayland and libdisplay-info:

```sh
git clone https://github.com/rivetsoft/apps.git
cd apps/apps/softcore
./install.sh               # builds Softcore, then asks for your password to install it
```

To try it without installing anything:

```sh
cargo build --release -p softcore
../../target/release/softcore              # from a desktop: opens in a window. From a TTY: takes the displays.
../../target/release/softcore --headless   # a display in memory, for checks and screenshots
```

With no GPU, in a container for example, `--headless` draws in software with Mesa's llvmpipe
(`SOFTCORE_SOFTWARE=1` does that even with a GPU).

Mod is Super on displays of its own, and Alt in a window. Mod+Return opens a terminal,
Mod+Shift+Slash shows every binding, and Mod+Shift+E leaves.

> **About "early".** Softcore runs on real hardware, started from a TTY or a login screen,
> with real keyboards and mice and screen sharing to real apps. Not yet checked: touchscreens, pens and tablets, three- and four-finger gestures, input methods,
> and machines with more than one GPU.
> The manual has the [honest list](docs/manual.md#what-isnt-built-yet).

## Learn more

- [The manual](docs/manual.md): settings, bindings, rules, displays, screen sharing,
  `softcore msg` and what isn't built yet
- [What changed](CHANGELOG.md) in each release, and [how a release is made](../../docs/releasing.md)
- [Softcore on the website](https://rivetsoft.org/softcore/), and its
  [docs](https://rivetsoft.org/docs/softcore/)
- [Rivet Shell and Rivetsoft's apps](../../README.md)
- [Contributing](../../CONTRIBUTING.md): how to send a change, and the rules it follows

## License

Softcore is dual-licensed as `MIT OR Apache-2.0`: use it under the [MIT license](LICENSE-MIT)
or the [Apache License 2.0](LICENSE-APACHE), at your option.

Softcore is built on [Smithay](https://github.com/Smithay/smithay) (MIT). It follows
[niri](https://github.com/YaLTeR/niri)'s behavior and uses none of its code.
The wallpaper in the pictures is Rivet at dusk, from the Rivetsoft website.
