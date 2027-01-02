# Changelog

## 0.11.1

- `softcore doctor` now says `rivet-tui`, the new name for rivetctl.

## 0.11.0

- An input method's list of candidates (fcitx5, IBus) shows by the caret: under it, above it where there is no room beneath, and never off the display's edge. It used to sit in the window's corner for GTK and Rivet apps, whose carets have no width.
- `softcore msg keyboard-layouts` lists the keyboard's layouts and the one in use, and `softcore msg keyboard-layout next` (or `prev`, or a number) switches. Rivet Shell's new Input Source item uses them.
- With `--headless`, `softcore msg debug button CODE press|release` presses a pointer's button, for checks.
- A program whose menu names itself as its parent, or whose menus name each other in a ring, is refused instead of leaving Softcore frozen.
- A program can no longer stop Softcore by placing a surface above itself, by offering a graphics buffer in a format that is no format, or by asking twice for a copy of the pointer.
- A program can no longer stop Softcore by shrinking a shared-memory pool to nothing, by handing a virtual keyboard a keymap file shorter than it says, or by asking for a screen copy of a region with a size below zero.
- Menus and panels that ask for sizes, offsets or margins in the billions are kept within reach instead of wrapping around.
- Activation tokens are forgotten once they are too old to use, so a program that asks for them without end no longer makes Softcore's memory grow.
- A program that keeps thousands of buffers open no longer leaves Softcore without files to open for the next window: Softcore asks for as many as it is allowed, and the programs it starts keep the usual limit.
- A window that claims to be millions of pixels across no longer stops Softcore when it closes on a machine that draws in software.
- **Edge swipes on touchscreens.** Swiping down from the top edge opens the overview, and swiping up from the bottom edge opens the launcher. `touch_edge_top` and `touch_edge_bottom` change what each does or turn it off, and a tap on the edge is still a tap. Not yet checked on hardware.
- **Pen buttons you can set.** `pen_button_1` and `pen_button_2` pick what a pen's buttons click as in apps that don't take pens: right, middle, back, forward or nothing. Apps that take pens still get the pen itself, with pressure, tilt and the eraser. Not yet checked on hardware.
- `touch_output` and `pen_output` put every touchscreen or tablet over the display you name, without a line for each device. A touch at the far edge of a touchscreen now lands on the display's last pixel instead of just past it.
- `softcore msg debug touch` and `debug pen` simulate touches and a pen with `--headless`, for checks.
- `softcore msg action keyboard-shortcuts-inhibit-on` gives the focused window every key, and `-off` takes them back.
- Restoring a session gives each window back its own folder or file, so two Files windows no longer come back showing the same folder.
- **Tablet pads.** The buttons, rings and strips on a drawing tablet's pad go to the app you're typing in, through tablet-v2. `softcore msg debug pad` simulates one with `--headless`. Not yet checked on hardware.
- With more than one display, a game or a video that has the whole of one is no longer held back by a display beside it that shows nothing new: its frames are drawn in time for each refresh.
- Windows sliding on one display keep to that display's refresh while another display is still.
- A display plugged in while another TTY has the screen is in use when you come back to Softcore, instead of staying dark until the next change.
- A display that is pulled out the moment after it was plugged in no longer ends the programs that were just asking about it.
- A frame the display refused is drawn again in full, instead of leaving the part that changed as it was until something else moved.
- A display that never answers for a frame no longer stops showing anything new: after a moment Softcore draws it again.
- The log says when a display is plugged in and the GPU has nothing left to drive it with.
- Changing a display's resolution or refresh rate, in the settings or with a tool such as wlr-randr, switches it in place: panels stay on it, and windows and workspaces stay where they were instead of moving to the next display and back.
- On a display that has to be set again to switch its variable refresh rate, `vrr=fullscreen` leaves it off instead of blanking the screen each time a window takes or leaves the whole display. `vrr=on` still keeps it on, and `softcore msg outputs` says which displays these are (`vrr_needs_modeset`).
- When a display is unplugged or turned off, the pointer moves to a display that's still there, instead of being lost off screen until the mouse moves.
- Panels and other shell surfaces on a display that's gone are told to close, instead of staying open for a display that isn't there.
- A display that comes back after it was unplugged, turned off, or changed resolution, or after the lid opens, goes back where it was instead of landing to the right of the others. A `position` in the settings still wins, and if another display now covers its old place it goes to the right as before.
- While the magnifier is on, the display is drawn again only when something under it changed, instead of on every pass, so zooming in no longer keeps the GPU busy redrawing a still screen.
- The first step of a window sliding after a rest now matches the display's refresh, so on a fast display (120 or 144 Hz) a slide no longer starts with a jump.
- On displays of Softcore's own, a program that keeps asking for frames without drawing anything new is answered once a refresh instead of as fast as it asks, so it no longer keeps Softcore busy for nothing. Anything new it draws is still shown at once.
- With more than one display, a window drawing on one no longer makes Softcore draw the others again for nothing.
- Your own language and formats, from `~/.config/locale.conf`, now apply to your Softcore session when you sign in.
- **Mice, touchpads and keyboards have more settings:** speed and acceleration for each, left-handed buttons, middle-click paste, wheel speed, tap and drag, ignoring the touchpad while typing, how a touchpad clicks and scrolls, Num Lock at sign-in and a keyboard layout for each window.
- Changes to tap-to-click and natural scrolling now apply at once, instead of the next time the device is plugged in.
- The keyboard's Num Lock and Caps Lock lights now show what's on.
- **Rivet Lockbox for sandboxed apps.** The Secret portal asks Rivet Lockbox first, then GNOME Keyring, then oo7, so Flatpak apps keep their passwords in Rivetsoft's keyring when it's installed.
- **GNOME apps follow your settings.** Apps that read GNOME's settings through the desktop now get your font, cursor, clock format, icon theme, title bar buttons and accent from Softcore, so they match the rest of your desktop without GNOME installed.
- **No GTK portal needed.** In a Softcore session, Softcore, Rivet Files and Rivet Shell answer what apps ask the desktop for: opening and saving, printing, notifications, picking an app, screen sharing and more. Passwords go to Rivet Lockbox, or to GNOME Keyring where Lockbox isn't installed. Running in the background, remote control and USB devices aren't offered yet, so an app asking for those is told no. docs/portal.md lists who answers what.
- An app that offers a wallpaper with a preview now asks you first, every time, instead of setting it right away.
- Apps set to start when you sign in now do: Softcore runs the entries in `~/.config/autostart` and `/etc/xdg/autostart`, through systemd where there is one.
- The Rivetsoft desktop has a login entry of its own, Rivetsoft, which starts Softcore with `XDG_CURRENT_DESKTOP=Rivetsoft:softcore`. Softcore keeps those names for everything it starts, so the desktop's default apps, Softcore's portal routing and startup apps meant for either name all work.
- On Arch, Softcore's own login entry moved to a new package, `softcore-session`, so the whole desktop (`rivet-desktop`) lists only Rivetsoft. Running Softcore on its own? `sudo pacman -S softcore-session` keeps it on the login screen, and pacman says so when it updates.
- `softcore doctor` checks the Rivetsoft entry too.

## 0.10.0

Your windows come back after a login. Also a magnifier, sticky, slow and bounce keys, and a lock screen that always gets your password, not some menu left open.

- **A magnifier.** Mod+Alt+8 turns zoom on and off, and Mod+Alt+= and Mod+Alt+- zoom in and out. The view follows the pointer, pushed along as it nears the edge, and jumps to a window as it takes the focus. The new Zoom settings have `zoom_follows`, `zoom_step` and `zoom_max`, and `softcore msg zoom in|out|off|toggle|set N` drives it from a script.
- **Sticky, slow and bounce keys.** In the Keyboard settings, `sticky_keys` makes Shift, Ctrl, Alt and Super pressed alone apply to the next key (twice to keep one on), `slow_keys` counts a key only once it's held for `slow_keys_delay`, and `bounce_keys` ignores a key pressed again within `bounce_keys_delay` of letting it go.
- Rivet's High contrast and Reduce motion switches reach other apps through Softcore's portal, as its contrast and reduced-motion settings, and Reduce motion stops Softcore's slides, springs and window effects.
- `bind.Super=` runs an action when Super is tapped on its own, so Super still works with other keys. Rivet Shell's Start Menu uses it.
- A program that opens Softcore's socket and sends nothing, or never finishes its request, no longer holds up the screen: a request has a quarter of a second and 64 KB.
- A sandboxed app (a Flatpak) in the background can no longer bring its own window forward and take the keyboard: it gets an activation token only while it has the keyboard.
- Mod+Alt+K shows and hides Rivet Shell's on-screen keyboard.
- **Window buttons you can read.** The float, maximize, restore and close buttons on title bars are now drawn sharp, stand out on light and dark bars, and sit level with the same room around them. Traffic lights have a rim that shows on pale bars, and more even spacing from the corner.
- **The lock screen always has the keyboard.** A menu left open when the screens locked kept the keyboard, so the password was typed into that app until a click. Locking now closes open menus and ends drags, no app can take the keyboard while locked, and a second lock screen is refused while the first is still running.
- **No shortcuts at the login screen.** `softcore --greeter` kept Softcore's default bindings, so Mod+Return opened a terminal, and Mod+E the file manager, as greetd's user before anyone signed in. The login screen now has no bindings; Ctrl+Alt+F1…F12 still switch TTYs.
- Reduce motion also turns off GNOME's enable-animations, which Firefox and GTK apps follow, and turns it back on when Reduce motion goes off, unless you changed it yourself in between.
- **Menus of sandboxed apps.** A sandboxed app's menu takes the keyboard only while the keyboard or the pointer is already on that app, so one in the background can't take what's typed into another window.
- **A lock screen that goes is started again.** If the lock screen's program dies while the screens are locked, Softcore starts one after a moment (`rivet-shell msg lock`, else `rivet-shell lock`), so the screens aren't left black with nowhere to type the password.
- **Shared windows go black while locked.** A window being shared or copied shows black while the screens are locked, and comes back when they unlock.
- **`softcore msg lock-state`** says whether the screens are locked and whether the lock screen is there.
- **Your windows come back after a login.** Softcore keeps which windows are open and where each stands: its display, workspace, column, width, tabs, or where it floats. At the next login a notification asks whether to reopen them (Restore, Not Now); Restore starts the apps again and puts each window back in its place. Apps start again as they would from the launcher: Rivet Files and Rivet Edit reopen what they had open, and other apps open what they are set to. Full screen isn't put back. `session_restore=always` skips the question and `off` turns it off; in Rivet Shell's Settings it is Reopen windows when you log in, on the Softcore page's Session card. An app that doesn't come back within a minute is given up on and isn't started again. `softcore msg session` shows what is kept, and `session save`, `restore` and `forget` drive it from a script.
- In Aged Beige and Retro, the title bar's maximize and float buttons light up under the pointer, as close does.

## 0.9.0

Softcore scrolls on FreeBSD now (alpha), and title bars can wear the app's icon.

- **FreeBSD.** Softcore builds and runs on FreeBSD 15, as an alpha, and each release has a FreeBSD download. Screen sharing and freezing apps in the background are Linux-only for now. The manual's FreeBSD section has the packages and setup.
- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- Retro's title bars show the window's name again instead of a row of empty boxes.
- Softcore's title bars show the app's icon where the title bar style or Rivet Shell's App icon setting asks for it.
- A new title bar height chosen in Rivet Shell's Appearance resizes Softcore's bars right away.

## 0.8.0

Title bars that match the rest of your desktop, including the beige one.

- Title bars are drawn in the Rivet look's own style, as Rivet Shell's Appearance sets them: the button look, side and buttons, the title's place, the height and how unfocused windows' bars look. `title_bar_height` and `title_bar_buttons` now follow the look when they're empty or `auto`, which is the new default.
- **Aged Beige.** In the desktop's new fourth style, windows have square corners, the focused one edged in its title bar's blue (orange in the dark version) and the rest in beige, and title bars fade from deep blue to teal with square buttons. The pointer is Rivet Beige.
- In Aged Beige, text on a selected row or button uses the selection's own color, so it stays readable on the accent.

## 0.7.0

Corners cut clean to the curve, and a choice of spring for your windows.

- **Round corners all the way.** A window's corners are cut to the curve of its border at any display scale, so no square corner shows past it. That covers its title bar, its subsurfaces and menus inside it, and the corners of a shadow the app draws itself. Full-screen windows stay square, and so, for now, do windows shown in HDR or another color space.
- **Spring, in three strengths.** `spring_strength` picks how far windows, columns, workspaces and the overview bounce past their place: `soft`, `medium` or `bouncy`. `medium` is the new default, so things are bouncier than before; set `soft` for the old feel.

## 0.6.0

Windows that can wobble, melt or burn if you ask them to, cursors of its own, and a pile of protocols you'll only notice once a game needs one.

- **Border styles.** Borders can be more than a line now: `border_style` picks solid (as before), gradient, turning (a gradient that slowly goes around the window), glow or double for the focused window, and `border_style_inactive` for the others. A window rule's `border-style` and `border-style-inactive` set them for the windows it fits. A gradient with no second color makes one from the accent, so it follows the desktop's colors. All of it is off by default, and a plain border draws exactly as before.
- **A light around the border.** `border_sweep=focus` sends a light around a window's border once as it takes the focus; `loop` keeps it going around. A rule's `sweep` sets it per window. A looping light and a turning gradient take a break on battery, under full-screen windows, while the session is locked or the displays are off, and after five minutes away. Nothing moves while `animations` is off or the desktop asks for less motion. Drawn in software, borders stay plain.
- **Wobbly floating windows.** `wobbly=subtle` makes a floating window you drag bend a little behind the pointer and settle like jelly when you stop; `wobbly=bouncy` bends it further. Its border, title bar and shadow bend with it. Off until set, and it stays still while animations are off or the desktop asks for less motion.
- **Window effects.** `open_effect`, `close_effect` and `minimize_effect` pick how a window opens, closes and goes to the scratchpad: `fade`, `vaporize` (it breaks into specks that drift off), `melt` (it melts into a puddle) or `burn` (an edge of fire eats across it). Opening and coming back from the scratchpad play it backwards. Window rules set them per app with `open-effect`, `close-effect` and `minimize-effect`. The quick fade stays the default; full-screen windows, software drawing and less motion always use it.
- **Rivet's own cursors.** The pointer now matches the desktop's style in apps that let Softcore draw it (GTK 4, Qt 6, Firefox, Chromium and the Rivet apps): Modern's dark arrow with a white edge, Retro's pixel-sharp paper arrow with an ink outline and a solid shadow in the accent, and Glass's see-through one. Change the style and the cursor changes with it.
- **Sharp at any scale.** Cursors are drawn for each display's exact scale, 1.5× included, so they stay crisp on HiDPI screens instead of being stretched. The busy cursor spins.
- A shape your cursor theme doesn't have now comes from the desktop's Xcursor theme.
- `cursor_theme` takes `rivet-modern`, `rivet-retro`, `rivet-glass`, a plugin's theme or an Xcursor theme's name. Leave it empty to follow the style. `system` uses the desktop's Xcursor theme, which is what empty used to mean.
- Plugins can add cursor themes made of SVG files (docs/cursors.md); for now they're installed by copying their folder.
- **The same cursor everywhere.** `softcore install` now also installs Rivet's three cursor themes as ordinary Xcursor and hyprcursor themes, and the programs Softcore starts are told which one is in use, so GTK 3 and X11 programs started after it show the same cursor as the rest (Retro's shadow in Rivet's default orange rather than your accent, unless you install it with `rivet-cursors install --accent`, below). `cursor_theme=system` and `env.XCURSOR_THEME` still have the last word.
- New `rivet-cursors` program: installs Rivet's cursor themes, and plugins', for other desktops too (GNOME, KDE Plasma, niri, Hyprland, Sway). Retro keeps its whole pixels in both formats. It comes in the Arch repository's `rivet-cursors` package, or from source (`cargo install --path crates/rivet-cursor`). Not yet checked on a real desktop.
- **A game keeps the display.** Another program's new window, other than a dialog for it, opens behind a full-screen window without the focus, instead of taking the full screen away; a rule's `focus=true` still brings it forward. The same program's new windows, such as a game's own dialogs, still end full screen.
- **Killed programs still close with an effect.** A program killed outright closes with its close effect, or the usual fade, from its last frame, instead of vanishing.
- **Full-screen windows open at the usual pace.** A window that opens full screen uses the usual quick fade, even when an open effect is set.
- **Games keep vsync without frame callbacks.** Softcore speaks wp-fifo and wp-commit-timing, which Mesa's Vulkan uses for FIFO, so a game's frames wait for the refresh, and one out of sight keeps going at about a frame a second instead of stopping. That includes a game behind a full-screen window or the lock screen, or on a display that's off.
- **Portal dialogs belong to their app.** xdg-foreign, versions 1 and 2: a file chooser or sharing question from the portal opens as the asking app's dialog, on top of it, with the focus, Flatpak apps included. Over a full-screen app it floats on top, and the app stays full screen.
- **Modal dialogs keep the keyboard.** A dialog marked modal (xdg-dialog) takes the focus whenever its parent would.
- **VR headsets can be leased.** On displays of its own, Softcore offers a headset to SteamVR or Monado through wp-drm-lease instead of using it as a display. Not offered to sandboxed apps, and not yet checked with a real headset.
- **Window rules can match a tag.** `tag=` in a rule matches the tag a program gives a window (xdg-toplevel-tag); `softcore msg windows` shows `tag` and `parent_id`.
- **The bell marks a window urgent.** A window that rings the bell (xdg-system-bell) without the focus is urgent, and so is its workspace, until it gets the focus.
- **Smaller protocols.** wp-alpha-modifier and wl_fixes are offered.
- **Hidden windows really slow down.** Windows behind a full-screen window or the lock screen, or on a display that's off, now get about a frame a second, as the manual says. Before, most kept drawing at full speed, and a game behind the lock screen could outrun the display.
- The default accent is now Rivet Shell's orange, so Softcore's own panels and Retro's cursor shadow match the rest of a new desktop.
- `softcore msg outputs` reports each display's SDR white setting (`sdr_white_setting`), so Rivet Shell's Displays page shows a display's own SDR white.

## 0.5.0

HDR, swipes that follow your fingers, and a warm welcome for the bar you brought from home.

- A game that asks to tear now tears on Intel graphics too, with `output.NAME=tearing=on`. Before, Intel's driver turned down every torn frame, so each one waited for the refresh. The pointer also stays on its own plane while a game tears, so the game's frames still go to the screen as they are.
- **HDR.** `output.NAME=hdr=on` shows a display in HDR when the display and the GPU can. Windows that aren't HDR keep their look, with their white as bright as `sdr_white` says (203 nits unless you say otherwise; a display or a window rule can set its own). HDR video and games are shown as they ask, rolled off gently above the display's peak, and a full-screen HDR game keeps direct scanout, and tearing where it's on. When the display or the GPU's driver can't, the display stays SDR and `softcore msg outputs` says why. Not yet checked on a real HDR display.
- **Color profiles.** `output.NAME=icc=FILE` applies a display's ICC profile to everything on it, in the display hardware's own color tables, so full-screen games get it too, at no cost to drawing. Softcore takes the profile off when it quits or you switch to another TTY with Softcore's keys, and clears one an earlier session left behind. Not yet checked on a calibrated panel.
- Programs can say what their colors mean (wp-color-management-v1), so HDR and wide-gamut pictures are converted to suit each display, SDR ones included.
- A second `output.NAME=` line for the same display now changes only what it names. Rivet Shell's Displays page no longer turns off VRR or tearing set in the settings file.
- Screen sharing records properly: each frame now carries its own time, so recorders no longer keep only the first frame and drop the rest as repeats. The manual's `gst-launch-1.0` line now says it reads video, which WirePlumber needs before it connects the recorder to the stream.
- **Touchpad gestures.** Three fingers on the touchpad swipe the strip sideways and the workspaces up and down, and four open and close the overview. Everything moves with the swipe and settles into place when you lift your fingers; a fast swipe goes further than a slow one.
- **Touchscreens.** Three fingers on the screen do the same, the apps get every other touch, and a tap on an app that doesn't take touch is a click. Each touchscreen and pen tablet follows its own display, turned or not (`input.NAME=output=DISPLAY` picks which).
- **Pens click in any app.** In an app that doesn't take pens, the tip and the pen's buttons click.
- **New Gestures settings:** turn them off, swap what three and four fingers do up and down, or set how far things move.
- Gestures, touchscreens and pens aren't checked on real hardware yet.
- **Freeze apps in the background.** `freeze_background=true` pauses an app once none of its windows has been in sight for a while (`freeze_after`, two minutes by default), and it wakes the moment one shows. Apps playing sound, media players, full-screen windows, busy apps and the desktop itself keep running. Off by default; a window rule's `freeze=on` or `freeze=off` decides for one app.
- **Sandboxed apps stay in their box.** Softcore speaks wp-security-context-v1, so a Flatpak app's windows work as before, but it isn't offered the protocols that would let it read the screen or the clipboard, type into other windows, list them, or draw over the desktop. `softcore msg windows` names a window's sandbox.
- **Bring your own bar, and your own tools.** Softcore now speaks the protocols the common standalone Wayland tools look for, so waybar, wlr-randr, kanshi, wf-recorder, hyprlock and friends work without Rivet Shell. `docs/softcore-compat.md` lists what was checked and how it went.
- Display tools (wlr-output-management): wlr-randr and kanshi see every display, on or off, and can change its mode, position, rotation, scale and variable refresh rate. What a tool applies lasts until Softcore stops, and stays in place when the settings file is read again; it is never written to the file. The display's other settings in the file, such as its color profile or HDR, still change when you edit them. Changing a monitor's variable refresh rate this way isn't checked on real hardware yet.
- Taskbars (wlr-foreign-toplevel-management): waybar's `wlr/taskbar` and other taskbars on this protocol list the open windows and can focus, close, fullscreen, maximize and minimize them. A minimized window goes to the scratchpad and comes back floating.
- Screen capture the older way (wlr-screencopy): hyprlock, wf-recorder, and grim and wayvnc builds from before ext-image-copy-capture can capture a display or part of one. When drawing on a GPU, the copy can go straight into a GPU buffer (dmabuf), which is what hyprlock's `path = screenshot` background asks for by default.
- Clipboard managers can use the newer ext-data-control protocol as well as the wlr one.
- **Night light.** wlsunset, gammastep and other night light programs that use wlr-gamma-control work on Softcore. Their tint goes into the display's own color tables under its color profile, so a profiled display stays calibrated while it warms up. A display showing HDR takes no tint. The tint comes off when the program quits, and while you're on another TTY you switched to with Softcore's keys.
- **Displays really turn off.** `power-off-monitors`, which Rivet Shell's idle settings use, now turns displays off instead of drawing them black. wlopm and wayvnc can turn single displays off and on (wlr-output-power-management), and `softcore msg outputs` says whether each display is on. Any key or pointer movement still wakes them all.

## 0.4.2

Columns that overshoot a little and settle, windows that open with a bounce, and colors that fade instead of jumping.

- **A little spring.** Columns, workspaces and the overview go a little past their place and settle back, at any refresh rate. `spring=false` has them ease in instead.
- Windows close quicker, and a new one opens with a small bounce.
- When the wallpaper or theme changes, window borders fade to the new colors instead of jumping.
- Title bars and Softcore's own panels (the keys panel, the chord panel, Leave Softcore?, the window switcher, the screenshot bar and the sharing picker) fade to new colors along with the borders.
- A panel that was open when the theme changed could keep the old colors. It now changes with everything else.
- When the desktop asks for less motion (GTK's `gtk-enable-animations` off), nothing slides, grows or zooms; windows still fade in and out.
- Rivet Calc opens floating. A window rule with `tiled` puts it in a column instead.

## 0.4.1

Game night: frames on time, variable refresh rate, every key for the game, and tearing if you ask for it.

- **Games' frames on time.** While a window has the whole display, Softcore draws each frame as close to the display's refresh as it safely can, so a game's newest frame makes that refresh instead of the next one. Everywhere else a frame is drawn as soon as something changes, instead of up to a refresh later.
- **Variable refresh rate.** `output.NAME=vrr=on` lets a display that can (VRR, FreeSync, Adaptive-Sync) follow the game's frame rate, and `vrr=fullscreen` only while a window has the whole display. `softcore msg outputs` says whether each display can and is, where it said no to both before.
- **Explicit sync** (linux-drm-syncobj) where the GPU's driver supports it, which NVIDIA's driver needs. A buffer from the GPU is used only once it's finished, so a game's frame never comes out half drawn or holds up the other windows.
- **Presentation time** (wp-presentation-time): games and video players learn when each frame reached the screen.
- **Every key for a game.** A game, remote desktop or virtual machine can ask for the keys Softcore would take (keyboard-shortcuts-inhibit), and gets them while it has the keyboard; Ctrl+Alt+F1 to F12 and `toggle-keyboard-shortcuts-inhibit` still work.
- A window with the whole display can go to the screen as it is, and is told which buffer formats allow that. Mesa's drivers (AMD, Intel) use it too, so their games go straight to the screen. Softcore's pointer now goes on the display's cursor plane, so it no longer has the screen drawn again whenever the pointer moves.
- Pointers from the cursor theme had red and blue swapped. They now have their own colors.
- `softcore msg windows` says which window has the whole display, what it shows (content-type: game, video, photo) and whether it asked to tear (tearing-control); `softcore msg outputs` says whether a display shows a window's own buffer, whether its frames are drawn late, and how many of those missed their refresh.
- **Tearing, if you let it.** `output.NAME=tearing=on` lets a game with the whole display that asks to tear (tearing-control, which Vulkan games send with vsync off) show each frame at once instead of waiting for the refresh. `softcore msg outputs` says whether a display is letting a game tear and how many frames were shown torn.
- Softcore builds again where libdisplay-info 0.4 has arrived (Arch), and still builds with 0.3.

## 0.4.0

Glass arrives: what's behind your windows shows through, and the text on them still reads.

- **Glass.** With `style=glass` in Rivet's look file, the blur takes its strength from Glass's Blur setting and keeps what shows through within a band of lightness (darker under dark glass, lighter under light glass), so text on glass stays readable over any wallpaper. Shell surfaces that ask for blur get it under Glass even with `blur` off. High contrast, or Glass's Reduce transparency, turns it back to solid. What Softcore starts gets `RIVET_GLASS_BAND=1`, so Rivet's apps know their glass can be more see-through.
- **Softcore's own surfaces in Glass.** Its title bars and its own panels (the keys panel, the chord panel, Leave Softcore?, the window switcher, the screenshot bar and the sharing picker) are glass too, over a blur of what is behind them.
- **Blur where a window asks for it.** A window can say which part of itself wants blur behind it (ext-background-effect); the rest of it gets none. A window that doesn't say is blurred behind all of it, as before.
- **Round corners for the blur.** The blur behind a window follows the window's round corners.
- **Cheaper blur in software.** Drawing in software, the blur is drawn from a picture at half the size, which costs about a quarter as much.

## 0.3.0

No more pointers left lying around in virtual machines, and Ctrl+Tab goes back to your apps.

- **Smooth in virtual machines.** In QEMU and other virtual machines without a graphics card (standard VGA, QXL, virtio-gpu without 3D), the screen no longer tears, shows half-drawn windows, or leaves copies of the pointer and old pieces of the panel and dock behind. Softcore now waits for each frame to finish drawing before it shows it, on displays that can't do that waiting themselves.
- In a virtual machine without a graphics card, moving the pointer over a Rivet app no longer has Softcore draw the whole window again each time. Softcore now redraws only what changed, and holds back windows whose new frames come out the same, so hovering costs Softcore about a seventh and the app about two thirds of the processor time it did.
- Window borders and shadows are drawn only around a window, not over all of it, so a window that redraws a lot (a terminal printing, a video) costs Softcore about a third of the processor time it did when drawing in software.
- Switching between the windows of the app in front moved from Ctrl+Tab to Alt+\` (above Tab on a US keyboard), with Alt+Shift+\` going the other way, so Ctrl+Tab changes tabs in apps again even with two of their windows open. A `bind.Ctrl+Tab=switch-app-windows` line in the settings file brings the old key back.
- `softcore msg workspaces` gives each workspace's own layout and scroll direction (`own_layout`, `own_scroll`), or null while it follows its display, so a panel can show them and offer a way back to the display's.
- On Arch Linux, Softcore is the `softcore` package in Rivet's pacman repository.
- `softcore doctor` knows the session entry of Softcore's Arch package, whose launcher is in `/usr/bin`.
- In a window on X11 without libxkbcommon-x11, Softcore stops at start with the command that installs it, instead of crashing.
- The keys panel and Settings spell "Center the column" and "Center short columns" the American way.

## 0.2.3

Undock, dock again, and your windows find their way home.

- The key shown filled in the accent on the screenshot and chord panels reads in the apps' on-accent color, and the chosen key in a chord's list is marked the way Rivet apps mark a selected row.
- Mod+E runs `rivet-files`, Rivet Files' command now.
- Windows come back to their screens after undocking and docking again. Each workspace remembers its display by make, model and serial number, so it returns even when the dock gives the display another connector, in its old order, one display at a time and after any number of cycles.
- Closing the laptop's lid with another display connected turns the laptop's screen off and moves its workspaces to another display; opening it brings them back. `lid_off_when_docked=false` turns this off.
- Unplugging a display no longer moves the focus away from the window you were on, and floating windows are moved onto a smaller display instead of hanging off its edge.
- `softcore msg workspace-homes` shows the display each workspace belongs on, and `softcore msg lid` shows the lid.
- **A Modern icon.** Packages now install its cleaner Modern icon. The Retro one is still in `data/`.

## 0.2.2

- **The login screen starts the Softcore you updated.** `install.sh` and `softcore install --system` now list Softcore through a small launcher, `/usr/local/bin/softcore-session`, which starts your own copy (the one Rivet Manager and rivetctl keep up to date in `~/.local/bin`) and only otherwise the one installed for everyone. Before, the login screen always started `/usr/local/bin/softcore`, so updates from Rivet Manager never reached the session. Rivet Manager and rivetctl move an old entry aside the next time they install or update Softcore.
- `softcore doctor` says which Softcore the login screen's session starts, with its version, and whether it is this one. Softcore's log also names its version and where it started from.

## 0.2.1

- **Apps draw on your graphics card.** Softcore now tells apps which graphics card it draws with, so their OpenGL, WebGL and video decoding run on it instead of falling back to the processor. Firefox gets hardware WebGL and WebRender again, so web pages that need WebGL, such as a video call's background blur, work, and X11 apps through Xwayland and video players find the card too.

## 0.2.0

- **A new home.** Softcore's source, releases and issues are now in
  [rivetsoft/apps](https://github.com/rivetsoft/apps), beside Rivet Shell and the Rivet apps, and
  its next release comes from there. The program, its login screen session and its settings
  file stay where they were, so nothing changes on a computer that has it.
- **Retro windows.** When the desktop's style is Retro (chosen in Rivet Shell's settings),
  windows get the Retro apps' ink: a quiet outline round the border, a hard shadow down and to the
  right, and Retro's small corners. The ink takes a little of the desktop's colors, so it still
  changes with the wallpaper, and the focused window's border keeps the accent or your gradient.
  Set Retro to Loud on the Appearance page of Rivet Shell's settings for full ink. Modern looks as
  it did.
- **Retro outline switch.** `retro_outline=false` leaves the ink outline off Retro windows and
  keeps their shadow and corners. Rivet Shell's Windows switch under Borders sets it.
- **A window switcher.** Super+Tab moves through the windows on this workspace, and releasing Super switches to the one you landed on. Super+Shift+Tab goes the other way. Ctrl+Tab does the same for the windows of the app in front, and does nothing when that app has one window. Each picture is a preview of the window.
- **Qt apps in Rivet's colors.** While Rivet Shell keeps a color scheme for Qt apps (it needs
  qt6ct), the apps Softcore starts, and the ones D-Bus and systemd start, are told to use it.
  A platform theme you set yourself, before Softcore or with `env.QT_QPA_PLATFORMTHEME=`, wins.
- **A login screen host.** `softcore --greeter COMMAND` shows one program, such as
  `rivet-shell greeter`, and stops when it ends, so greetd can run its login screen under Softcore in place
  of cage. No session, portal or X11 programs start around it.
- **Floating workspaces.** Set `layout=floating` to make windows float the way most desktops
  do, for everything, one display (`output.NAME=layout=floating`) or one workspace
  (`workspace.NAME=layout=floating`). Mod+Ctrl+V switches the workspace in view between
  floating and scrolling; its windows stay where they are on screen. Scrolling is still the
  default.
- **Snapping.** Drag a floating window to the left or right edge of the screen to fill half
  of it, to a corner for a quarter, or to the top for all of it. Its edges also line up with
  the screen's and other windows' as you move it. Drag it away and it gets its size back.
- **Title bars, if you want them.** `title_bars=floating` or `on` puts a bar over windows
  with their name and buttons to float, maximize and close them. Drag the bar to move the
  window, or double-click it to maximize. The bars take the Rivet colors, and their height,
  colors and button side can be set; a rule can turn one off for a program that draws its
  own.
- `softcore msg workspaces` gives each workspace's `layout`, for a panel switch.
- **Apps follow the desktop's dark or light and its accent.** GTK, libadwaita, Qt, Firefox and
  Electron apps take dark or light, the accent and the contrast from the same place Rivet's
  apps do, and change with them while they run.
- **Screenshots from apps use Softcore's chooser.** An app that takes a screenshot through the
  desktop portal gets the same chooser as Print: drag out an area, click a window or take the
  whole display. The picture is saved with your other screenshots.
- **Apps can pick a color from the screen.** A color picker in any app that asks the desktop
  portal waits for a click and gets the color under it.
- **Apps can keep the screen awake.** A video or a call in a window that isn't in front keeps
  the screen from dimming and locking, and can keep the computer from suspending.
- **Apps' shortcuts work in any window.** Push to talk and other shortcuts an app asks for get
  the keys it suggests when nothing else uses them, and a binding gives keys to the rest
  (`app-shortcut APP ID`).
- **Apps can set the wallpaper** through Rivet Shell, after you allow it.
- **Every desktop portal goes somewhere on purpose.** The portal settings Softcore installs
  name a backend for each one, and the manual has a table of which and why.
- A column you center stays centered when you click it or its window takes the focus, even when every column fits on the screen.
- The keys panel, the question before leaving, the chord list and the screenshot keys take the desktop's colors: headings and the main key in the accent, key caps tinted with it, in light and dark.
- The keys panel groups the keys under headings (Focus, Windows and columns, Workspaces and displays, Screenshots, Apps and session) in three columns, and keys that do the same thing share a line.
- `softcore --headless` draws in software with Mesa's llvmpipe when there is no GPU, so it runs in a container with no /dev/dri. `SOFTCORE_SOFTWARE=1` draws in software even with a GPU.
- Programs that capture the screen, such as wayvnc, are told what changed in each picture and get the next one when something has, so a VNC viewer keeps updating instead of showing the first picture only.
- `softcore msg windows` says where each window is on its display, in pixels.
- A virtual pointer, such as a remote desktop's, moves on the display it was made for, or the one the pointer is on, instead of always the first.

## 0.1.0

The first release, an early pre-release.

- **Softcore, a scrolling Wayland compositor for the Rivet desktop.** Windows sit in columns
  on a strip that runs off both sides of the screen, and you scroll through them. Opening a
  window never shrinks the others.
- **Columns of any width**, holding one window or several. Mod+R steps through the widths,
  Mod+F makes a column as wide as the screen, and a window can be made shorter or taller in its
  column.
- **Workspaces per display**, with an empty one always last. Unplug a display and its
  workspaces move to another, then go back when it returns.
- **Up and down too**: a workspace can scroll vertically, which suits a tall display.
- **Tabs, floating windows and scratchpads.** A column can show its windows as tabs, any
  window can float, and named scratchpads come and go on a key. A floating window goes to
  another display on the same keys as a column, or by dragging it there.
- **The overview** shows every workspace of each display at once. Click a window or a
  workspace to go there.
- **Bindings for anything**, in one settings file of plain `key=value` lines that Softcore
  reads again when you save it. If you know niri's actions and `niri msg`, you know
  Softcore's.
- **Chords**: press one key, then another. A panel shows what can come next, and H, J, K and L
  work in it. Mod+Shift+/ shows every binding.
- **Rules** tell a window which workspace to open on, whether to float, and how see-through to
  be.
- **Screen sharing is built in.** The picker shows a card with a live preview for each display
  and window, and a shared window stays shared even when it is scrolled off screen.
- **Screenshots**: Print or Mod+S, then drag out an area, click a window or take the whole
  screen. The picture is saved and copied, and E opens it in Rivet Snip.
- **Dressed like the Rivet desktop**: borders and Softcore's own panels use the desktop's
  colors and change when the wallpaper does. Rivet Shell knows its workspaces, windows and
  displays, and any panel or dock made for layer-shell compositors works too.
- **Panels that overlap work as they look**: where a panel only takes clicks in part of itself,
  the pointer reaches the panel beneath it everywhere else, so a handle drawn there can be
  pointed at and clicked.
- **Also**: blur behind see-through windows and panels, shadows, animations, touchpad
  gestures, X11 programs through Xwayland, a lock screen, and `softcore msg` with an event
  stream for scripts.
- **Install for everyone** from the release download or from source with `install.sh`, which
  also adds Softcore to the login screen's list of sessions. `./install.sh --uninstall` takes
  it away again.
