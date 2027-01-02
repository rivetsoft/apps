# Rivet Shell setups

A saved setup is a named snapshot of how Rivet Shell is set up, to back up or to use on another computer. (It was called a profile until Profile became the page with your picture; the file and its format keep that name.)
Rivet Shell's Settings has an Import / Export page, in the Rivetsoft group:

- **Export…** writes the setup to one file (`NAME.rivet-profile`), and **Import…** opens one.
  No server needed.
- **With Burrow Bubble paired**, **Save to Burrow Bubble** keeps the setup on your server under
  the setup name, replacing one with the same name. The list shows every setup there with
  the computer and day it came from; **Preview** pulls one down, and **Delete** removes it. The web
  app lists them too (Preferences, Shell profiles). This is apart from settings sync: nothing
  changes on a computer until you apply a setup there.
- **Opening a setup** shows what it would change, part by part, before anything does. **Apply**
  uses it and keeps the setup it replaced; **Undo** puts that back, until the next setup is
  applied.

The code is `apps/rivet-shell/src/profile.rs` (what goes in, applying, Undo) and
`settings_app/profiles_page.rs` (the page); the server's side is
`src/shell_profiles.rs` in
[rivetsoft/burrow-bubble](https://github.com/rivetsoft/burrow-bubble).

## What a setup holds

Lines of Rivet Shell's settings file (`~/.config/rivet-shell/settings`), by the part of the shell
they're for, as the preview names them. A name ending in a dot stands for every line it begins.

| Part | Settings |
| --- | --- |
| Panels | `panel_count`, `panel.` (each panel, its items and groups), `clock_format`, the workspaces' `ws_*`, the AI item's `ai_*`, the media item's `media_*`, `vol_*`, `bright_*`, `batt_*`, `power_*`, `tray_*`, `launcher_icon`, `launcher_custom`, `quick_icon`, `appmenu_*` |
| Dock | `dock`, `dock_apps`, `dock_icon`, `dock_reserve`, `dock_running`, `dock_open_apps`, `dock_places`, `dock_hide`, `dock_look` |
| Widgets | `widget_count`, `widget.`, `widget_side`, `hud_corner`, `hud_grid`, `desktop_grid`, `weather_place`, `weather_at`, `weather_units` |
| Launcher | `launch_*`, `launcher_font` |
| Look | `theme` (light or dark), `accent`, `follow_desktop_colors`, `surface_*`, `secondary`, `tertiary`, `color_use`, `text_size`, `font`, `palette`, `icon_theme`, `color_mode`, `scheme_type`, `matugen`, `matugen_contrast`, `look`, `blur`, `border_*`, Softcore's look (`comp_*`, `softcore_color.`), `browser_*`, `themed_apps`, `qt_colors`; and the desktop's style (Modern or Retro, and Retro's strength) |
| Wallpaper | `wallpaper`, `wall_transition`, `wall_transition_ms` |
| Lock screen | its look: `lock_blur`, `lock_power`, `lock_modern`, `lock_retro`, `lock_date`, `lock_user`, `lock_battery`, `lock_media`, `lock_dim`, `lock_note` |
| Notifications | `notifications`, `note_*`, `osd*`, `night_kelvin`, `clip_*`, `after_screenshot`, `ask_passwords` |
| Plugins | `plugins` (which are on) and `plugin.` (each plugin's settings) |

**Pictures go along.** `wallpaper`, `launcher_custom` and `appmenu_custom` can name a picture on
this computer. The picture itself goes in the file (PNG, JPEG, WebP or SVG; a wallpaper up to
20 MB, an icon up to 1 MB), and applying the setup puts it in
`~/.config/rivet-shell/profile-pictures/`, under a name made from the setting and the picture,
never one the file gives. A picture that's missing or too big stays behind, the preview says
so, and the computer keeps its own. An icon's name (not a file) goes as it is.

**Screens are matched.** Panels and widgets put on one screen keep that screen when this computer
has one by the same name; otherwise they go to the screen in the same place in this computer's
order (a panel on the second screen there goes on the second screen here).

## What stays on each computer

| Settings | Why |
| --- | --- |
| `display.`, `wallpaper.` (a picture per screen), `matugen_screen` | Screens, their scale and arrangement, are this computer's |
| `wallpaper_dir`, `wallpaper_dirs` | Folders on this computer |
| `quick_vpn`, `zerotier_networks` | This computer's network |
| `idle_*`, `lock_on_sleep` | Idle and power times suit the hardware (a laptop, a desktop) |
| `hook.`, `lock_cmd`, `picture_editor` | Commands to run: a setup from elsewhere never brings one in |

Rivet Shell keeps no keyboard shortcuts of its own (`keys.*`) yet: its keys are Softcore's
bindings, in Softcore's settings file, which a setup doesn't touch.

A test in `profile.rs` fails when a setting is added to the settings file without being put in
one of these two lists.

## Applying, and Undo

Applying replaces this computer's portable settings with the setup's and leaves every other
line as it is. Only lines of the parts above are taken from a setup, whoever made it; a line
naming a file, a command or a screen setting is dropped as the file is read. The only things
written are the shell's settings file, the pictures folder above, the kept setup
(`~/.config/rivet-shell/profile-backup`) and the desktop's style, through the same call the
Appearance page makes.

The kept setup is this computer's own portable settings and style from just before. Undo puts
those back and leaves what changed since outside a setup (a display, an idle time) as it is.

## The file

A setup file is JSON:

```json
{
  "kind": "rivet-shell-profile", "format": 1,
  "name": "Desk", "computer": "studio-desktop", "made": 1765843200,
  "style": "retro", "strength": "calm",
  "screens": ["DP-1", "HDMI-A-1"],
  "settings": "accent=#3584e4\npanel_count=1\npanel.0=…\n",
  "pictures": { "wallpaper": { "name": "hills.jpg", "data": "BASE64" } },
  "left": []
}
```

`left` names the picture settings whose picture stayed behind. A file of a newer `format` is
refused with a word to update Rivet Shell. Burrow Bubble keeps the same JSON, with `computer` set
to the paired device that saved it and `made` to the server's time.
