# Softcore with standalone Wayland tools

Rivet Shell is Softcore's own desktop, but Softcore doesn't need it. Most of the usual standalone Wayland tools (bars,
launchers, lockers, notification daemons and the rest) work on Softcore too,
through the same Wayland protocols they use on Sway, niri and Hyprland. This page says which
tools were checked, how they did, and which protocols Softcore offers next to those compositors.

How it was checked: each tool ran against `softcore --headless` (a display in memory, GPU
drawing) on CachyOS, with Arch's packages of the tools, on 2026-12-23, from the branch that added
wlr-output-management, wlr-foreign-toplevel-management, wlr-screencopy and ext-data-control.
wlsunset, gammastep and wlopm were checked the same way later that day, from the branch that
added wlr-gamma-control and wlr-output-power-management, and wayvnc again with them.
"Works" means the tool connected, did its job and the result was checked: a screenshot of what
it drew, the file it wrote, or the state it reported back. Anything that needs a person (typing a
password, clicking, a real monitor) is noted where it wasn't exercised.

## The tools

| Tool | Version | Kind | Status | Through | Notes |
| --- | --- | --- | --- | --- | --- |
| waybar | 0.16.0 | Bar | Works | layer-shell, ext-workspace-v1, wlr-foreign-toplevel-management | `ext/workspaces` lists each display's workspaces and which one is shown; `wlr/taskbar` lists the open windows. Clicking a workspace or a window button asks Softcore to show it. |
| yambar | — | Bar | Not tested | layer-shell, wlr-foreign-toplevel-management | Only in the AUR, so not installed. Its `foreign-toplevel` module uses a protocol Softcore now has; its workspace modules are for river and sway only. |
| nwg-panel | 0.12.4 | Bar | Partly | layer-shell | The panels draw, with the clock, tray, controls and the rest. Its workspace and taskbar modules talk to Sway, Hyprland, niri or dwl over their own IPC, so they have nothing to show on Softcore. |
| fuzzel | 1.15.1 | Launcher | Works | layer-shell | |
| wofi | 1.5.3 | Launcher | Works | layer-shell | |
| rofi | 2.1.2 | Launcher | Works | layer-shell | Rofi's own Wayland backend (rofi-wayland was merged into rofi 2.0). |
| mako | 1.11.0 | Notifications | Works | layer-shell | |
| SwayNotificationCenter | 0.12.7 | Notifications | Works | layer-shell | Pop-ups and the control center. |
| swaylock | 1.8.6 | Locker | Works | ext-session-lock-v1 | Locks every display. Unlocking with a password wasn't exercised. |
| hyprlock | 0.9.8 | Locker | Works | ext-session-lock-v1, wlr-screencopy | Crashed at start before Softcore had wlr-screencopy; locks now. Unlocking with a password wasn't exercised. |
| swayidle | 1.9.1 | Idle | Works | ext-idle-notify-v1 | `timeout` and `resume` both fire. |
| hypridle | 0.1.8 | Idle | Works | ext-idle-notify-v1 | Its listener fires on idle. Inhibitors from systemd-logind still hold back its actions, as on any compositor. |
| Idle inhibitors | — | Idle | Offered | idle-inhibit-unstable-v1 | Players and browsers that keep the screen awake use it; not exercised with a client here. |
| fcitx5 | 5.1.25 | Input method | Works | input-method-v2, virtual-keyboard, text-input-v3 | Connects as the input method. Typing through it into an app wasn't exercised. |
| IBus | 1.5.35 | Input method | Not tested | input-method-v2, text-input-v3 | `ibus-daemon` wouldn't start from a copy unpacked outside the system folders. `ibus-wayland` speaks input-method-v2, which Softcore offers. |
| grim | 1.5.0 | Screenshot | Works | ext-image-copy-capture-v1 (wlr-screencopy for older grim) | A whole display and a region (`-g`). |
| slurp | 1.5.0 | Screenshot | Works | layer-shell | Its selection overlay draws; picking an area with the pointer wasn't exercised. |
| wf-recorder | 0.6.0 | Recording | Works | wlr-screencopy | Didn't start before; now records, a new frame whenever the screen changes. |
| OBS Studio | 33.0.3 | Recording | Not tested | xdg-desktop-portal ScreenCast (`softcore portal`), PipeWire | Needs a PipeWire session and a click in Softcore's sharing picker, which a headless check can't give. It's the same portal browsers use to share a screen. |
| wayvnc | 0.10.2 | Remote desktop | Works | ext-image-copy-capture-v1, virtual keyboard and pointer, wlr-output-power-management | A VNC client got the whole screen. With the displays off, a VNC client connecting turned them back on. |
| wtype | 0.4 | Typing | Works | virtual-keyboard | Sends its keys; which window gets them is up to the keyboard focus. |
| wlrctl | — | Automation | Not tested | virtual-keyboard, virtual-pointer, wlr-foreign-toplevel-management | Only in the AUR. Every protocol it uses is offered. |
| wl-clipboard | 2.3.0 | Clipboard | Works | ext-data-control-v1 (wlr-data-control for older builds) | `wl-copy` and `wl-paste`, including `--watch`. |
| cliphist | 0.7.0 | Clipboard history | Works | through `wl-paste --watch` | Keeps every copy, newest first. |
| wlr-randr | 0.5.0 | Displays | Works | wlr-output-management | Lists displays, on and off; changes position, scale and rotation; turns a display off and on again. A mode the display doesn't have, or turning every display off, is refused. |
| kanshi | 1.9.0 | Displays | Works | wlr-output-management | Applies a profile when its displays are there. |
| wlopm | 1.0.0 | Display power | Works | wlr-output-power-management | Lists each display on or off, turns one or all (`'*'`) off and on, and sees `softcore msg action power-off-monitors` too. |
| wlsunset | 0.4.0 | Night light | Works | wlr-gamma-control | Sets its ramp, which `softcore msg outputs` reports (white at 3500 K: red 1.0, green 0.77, blue 0.50), and it comes off when wlsunset quits. On a display showing HDR it's told the display can't. |
| gammastep | 2.0.11 | Night light | Works | wlr-gamma-control | `-m wayland -O 3000` sets and holds its ramp. While another program has the display, it says the display doesn't support gamma. |

Changing a real monitor's resolution or refresh rate through wlr-randr or kanshi, and variable
refresh rate, go through the same code as `output.NAME=mode=` in the settings, but were only
checked headless, where a display has one mode. In the same way, a night light's tint on a real
display's gamma table and a real display going dark were only checked headless, where a display
in memory keeps the ramp without showing it and draws black while off.

What a display tool applies lasts until Softcore stops, and is kept when the settings file is
read again; it is never written to the file. Put it in `~/.config/softcore/settings` to keep it.

## Protocols

What each compositor advertised (`wayland-info`), by interface and version. Softcore, Sway and
niri were each started and asked; Sway headless with its software renderer (so no
linux-dmabuf), niri nested in a window (so without the globals it only offers on a display of
its own, like DRM leasing and gamma control). Hyprland needs a GPU and a newer xdg-shell than the
nested host had, so its column lists the global interfaces compiled into Hyprland 0.57, without
versions. "(new)" marks what Softcore added in December 2026.

| Global | Softcore | sway 1.12 | niri 26.04 | Hyprland 0.57 |
| --- | --- | --- | --- | --- |
| `ext_background_effect_manager_v1` | 1 | — | 1 | yes |
| `ext_data_control_manager_v1` | 1 (new) | 1 | 1 | yes |
| `ext_foreign_toplevel_image_capture_source_manager_v1` | 1 | 1 | — | yes |
| `ext_foreign_toplevel_list_v1` | 1 | 1 | 1 | yes |
| `ext_idle_notifier_v1` | 2 | 2 | 2 | yes |
| `ext_image_copy_capture_manager_v1` | 1 | 1 | — | yes |
| `ext_output_image_capture_source_manager_v1` | 1 | 1 | — | yes |
| `ext_session_lock_manager_v1` | 1 | 1 | 1 | yes |
| `ext_transient_seat_manager_v1` | — | 1 | — | — |
| `ext_workspace_manager_v1` | 1 | 1 | 1 | yes |
| `hyprland_ctm_control_manager_v1` | — | — | — | yes |
| `hyprland_focus_grab_manager_v1` | — | — | — | yes |
| `hyprland_global_shortcuts_manager_v1` | — | — | — | yes |
| `hyprland_input_capture_manager_v1` | — | — | — | yes |
| `hyprland_lock_notifier_v1` | — | — | — | yes |
| `hyprland_surface_manager_v1` | — | — | — | yes |
| `hyprland_toplevel_export_manager_v1` | — | — | — | yes |
| `hyprland_toplevel_mapping_manager_v1` | — | — | — | yes |
| `hyprland_workspace_image_capture_source_manager_v1` | — | — | — | yes |
| `mutter_x11_interop` | — | — | 1 | — |
| `org_kde_kwin_server_decoration_manager` | — | 1 | — | yes |
| `wl_compositor` | 5 | 6 | 6 | yes |
| `wl_data_device_manager` | 3 | 3 | 3 | yes |
| `wl_fixes` | 1 (new) | 1 | — | yes |
| `wl_output` | 4 | 4 | 4 | yes |
| `wl_seat` | 9 | 9 | 9 | yes |
| `wl_shm` | 2 | 2 | 2 | yes |
| `wl_subcompositor` | 1 | 1 | 1 | yes |
| `wp_alpha_modifier_v1` | 1 (new) | 1 | — | yes |
| `wp_color_manager_v1` | 1 | — | — | yes |
| `wp_color_representation_manager_v1` | — | 1 | — | — |
| `wp_commit_timing_manager_v1` | 1 (new) | — | — | yes |
| `wp_content_type_manager_v1` | 1 | 1 | — | yes |
| `wp_cursor_shape_manager_v1` | 2 | 2 | 2 | yes |
| `wp_drm_lease_device_v1` | 1 (new, on displays of its own) | — | — | yes |
| `wp_fifo_manager_v1` | 1 (new) | — | — | yes |
| `wp_fractional_scale_manager_v1` | 1 | 1 | 1 | yes |
| `wp_linux_drm_syncobj_manager_v1` | 1 (on displays of its own) | — | — | yes |
| `wp_pointer_warp_v1` | — | — | — | yes |
| `wp_presentation` | 2 | 2 | 2 | yes |
| `wp_security_context_manager_v1` | 1 | 1 | 1 | yes |
| `wp_single_pixel_buffer_manager_v1` | 1 | 1 | — | yes |
| `wp_tearing_control_manager_v1` | 1 | 1 | — | yes |
| `wp_viewporter` | 1 | 1 | 1 | yes |
| `xdg_activation_v1` | 1 | 1 | 1 | yes |
| `xdg_system_bell_v1` | 1 (new) | — | — | yes |
| `xdg_toplevel_tag_manager_v1` | 1 (new) | 1 | — | yes |
| `xdg_wm_base` | 7 | 5 | 7 | yes |
| `xdg_wm_dialog_v1` | 1 (new) | — | — | yes |
| `xx_hotkey_manager_v1` | — | — | — | yes |
| `zwlr_data_control_manager_v1` | 2 | 2 | 2 | yes |
| `zwlr_export_dmabuf_manager_v1` | — | 1 | — | — |
| `zwlr_foreign_toplevel_manager_v1` | 3 (new) | 3 | 3 | yes |
| `zwlr_gamma_control_manager_v1` | 1 (new) | 1 | — | yes |
| `zwlr_layer_shell_v1` | 5 | 5 | 5 | yes |
| `zwlr_output_manager_v1` | 4 (new) | 4 | 4 | yes |
| `zwlr_output_power_manager_v1` | 1 (new) | 1 | — | yes |
| `zwlr_screencopy_manager_v1` | 3 (new) | 3 | 3 | yes |
| `zwlr_virtual_pointer_manager_v1` | 2 | 2 | 2 | yes |
| `zwp_idle_inhibit_manager_v1` | 1 | 1 | 1 | yes |
| `zwp_input_method_manager_v2` | 1 | 1 | 1 | yes |
| `zwp_keyboard_shortcuts_inhibit_manager_v1` | 1 | 1 | 1 | yes |
| `zwp_linux_dmabuf_v1` | 5 | — | 3 | yes |
| `zwp_pointer_constraints_v1` | 1 | 1 | 1 | yes |
| `zwp_pointer_gestures_v1` | 3 | 3 | 3 | yes |
| `zwp_primary_selection_device_manager_v1` | 1 | 1 | 1 | yes |
| `zwp_relative_pointer_manager_v1` | 1 | 1 | 1 | yes |
| `zwp_tablet_manager_v2` | 1 | 1 | 1 | yes |
| `zwp_text_input_manager_v1` | — | — | — | yes |
| `zwp_text_input_manager_v3` | 1 | 1 | 1 | yes |
| `zwp_virtual_keyboard_manager_v1` | 1 | 1 | 1 | yes |
| `zxdg_decoration_manager_v1` | 2 | 1 | — | yes |
| `zxdg_exporter_v1` | 1 (new) | 1 | — | — |
| `zxdg_exporter_v2` | 1 (new) | 1 | 1 | yes |
| `zxdg_importer_v1` | 1 (new) | 1 | — | — |
| `zxdg_importer_v2` | 1 (new) | 1 | 1 | yes |
| `zxdg_output_manager_v1` | 3 | 3 | 3 | yes |

The globals added later that day (fifo, commit-timing, xdg-foreign and the rest) were checked
headless the same way, on Fedora 44: vkcube
(vulkan-tools 1.4.341, Mesa 26.2) in FIFO drew 300 frames in 5.4 s, its frames paced through
wp-fifo and wp-commit-timing (594 barrier waits and 294 timestamps in its Wayland log), while
IMMEDIATE and MAILBOX drew the same 300 in under 0.2 s. A GTK 4 window asking the portal for a
file (xdg-desktop-portal 1.22 with its GTK backend 1.15) exported itself with xdg-foreign v2;
the GTK 3 portal imported it with v1, and its file chooser opened floating, focused, with the
app's window as its parent (`parent_id` in `softcore msg windows`). A VR headset lease needs a
headset, so wp-drm-lease wasn't exercised.

On a real display (Intel HD 520 at 60 Hz), vkcube and vkgears in FIFO then ran at 45 to 50 fps:
Softcore let a timed frame go a refresh after the one it was timed for. It now releases a waiting
frame in time to reach the screen at the refresh it was timed for, and a test that times frames as Mesa does holds it to
600 frames in 600 refreshes. Headless, vkcube drew 600 frames in 10.06 s after the fix. Not yet
re-checked on a real display.

## Gaps

What the others offer and Softcore doesn't yet, with what it holds back:

- **ext-transient-seat**: a second seat for a remote desktop's own pointer and keyboard.
- **wlr-export-dmabuf**: the old wlrobs OBS plugin. wlr-screencopy and ext-image-copy-capture,
  which Softcore offers, replaced it, and OBS shares the screen through the portal.
- **text-input v1**: only Chromium and Electron before 135 used it for input methods
  (`--enable-wayland-ime`); since then they use text-input v3, which Softcore offers.
- Compositor IPC: tools with modules for one compositor's own socket (Sway's, Hyprland's,
  niri's) don't know Softcore's. `softcore msg` and `softcore msg event-stream` are its own.
