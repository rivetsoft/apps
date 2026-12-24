# Cursors

Softcore draws the pointer from `crates/rivet-cursor`. Rivet Shell's Appearance page picks the theme
and size, and plugins can add themes.

## Rivet's own themes

There's one theme for each style, drawn in `crates/rivet-cursor/src/draw.rs` as SVG on a square of 24
units. Every cursor is drawn again for the display it's on, at its size times the display's exact
scale, fractional ones included (36 pixels for 24 at 1.5x), and shown at its logical size, so each of
its pixels is one of the display's. It's still one small buffer per frame, so the cursor plane keeps it.
Pictures are kept per shape and scale, and drawn again only when the theme, size, style or accent changes.

| Theme | Id | How it's worn |
| --- | --- | --- |
| Rivet Modern | `rivet-modern` | Near-black with a white edge and a soft shadow. |
| Rivet Retro | `rivet-retro` | Paper with an ink line and a hard shadow in the desktop's accent. It's drawn without smoothing, in whole pixels: past 24 pixels it's drawn at 24 (or a whole fraction of the size) and each pixel becomes a block, as pixel art is scaled. |
| Rivet Glass | `rivet-glass` | See-through white over a pale blue, with a light edge, a dark hairline and a wide soft shadow. |
| Rivet Beige | `rivet-beige` | Aged Beige's: a warm white with a plain black line and no shadow, drawn in whole pixels as Retro is. Waiting is an hourglass, its sand in the desktop's accent, in place of the busy ring. |

The shapes are shared. Each cursor is made of layers, such as an arrow and the badge over it. A layer's
outline is drawn around all of its shapes at once, and only outside them, so overlapping shapes read
as one and Glass shows what's under it rather than its own edge. They cover every CSS cursor name
(the ones the cursor-shape protocol sends). The one-way resize cursors use the two-way pictures, and
X's old names (`left_ptr`, `hand2`, `xterm`…) map to the CSS ones (`ALIASES`). The busy ring
(`wait`, `progress`) turns: 12 frames of 75 ms. Softcore sets a timer for the next frame only while a
turning cursor is on screen.

## Choosing one: `cursor_theme`

Softcore's `cursor_theme=` is a `rivet_cursor::Choice`:

| Value | Theme |
| --- | --- |
| empty (the default) | Rivet's own for the desktop's style (`style=` in `~/.config/rivet/look`) |
| `system` | the desktop's Xcursor theme, `XCURSOR_THEME` (what empty meant before) |
| `rivet-modern`, `rivet-retro`, `rivet-glass` | that Rivet theme, whatever the style |
| `PLUGIN/ID` | a plugin's theme |
| anything else | an Xcursor theme by its folder's name (`Adwaita`, `breeze_cursors`) |

A plugin's theme that's gone falls back to the style's. An Xcursor theme's name that isn't installed falls back to the desktop's Xcursor theme, and Softcore logs it. Xcursor themes are looked for where Xcursor looks: `XCURSOR_PATH` when it's set, else `~/.local/share/icons`, `~/.icons`, each of `XDG_DATA_DIRS`' `icons` and `/usr/share/pixmaps`. A shape the chosen theme doesn't have comes from the
desktop's Xcursor theme (`XCURSOR_THEME`), then the theme's arrow, so a plugin theme can draw only
the main shapes. Softcore already watches the look file and the
desktop's colors (`src/watch.rs`), so choosing Retro on Appearance switches the cursor in the same
moment, with no extra wiring. A new accent redraws Rivet's themes. `cursor_size` (8 to 256, default 24)
is the size in logical pixels.

## The picker

The Cursor card on Rivet Shell's Appearance page, shown when Softcore is the compositor
(`apps/rivet-shell/src/settings_app/cursor_pick.rs`), has one card per theme, each showing four of its
cursors. Match style comes first, then Rivet's three, the plugins' themes and the system's. A size
slider runs from 16 to 96. It writes `cursor_theme` (Match style takes the line out) and `cursor_size`
with `softcore settings set`. The size is written when the slider is let go.

## A plugin's theme

The idea is the one hyprcursor has, SVG pictures with a manifest giving hot spots in the picture's own
units, written for Rivet: the manifest is the same `key=value` lines as every Rivet settings file, the
folder is used as it is with no packing step, and the theme arrives as a plugin.

A plugin adds a theme with a line in its `plugin.conf`:

```ini
name=Bubbly Cursors
description=Round cursors in soft colors
author=Someone
version=1.0
license=MIT
cursor.bubbly=softcore|Bubbly|cursors
```

`cursors` is a folder inside the plugin's folder (one outside it is dropped) with one SVG per cursor
and a `cursors.conf`:

```ini
# NAME=FILE|X,Y: the picture and its hot spot, in the SVG's own width and height
default=default.svg|4.5,2.5
pointer=pointer.svg|9.3,2.2
text=text.svg|12,12
# NAME=FILE FILE…|X,Y|MS: frames, each shown MS milliseconds
wait=wait-1.svg wait-2.svg wait-3.svg wait-4.svg|12,12|90
# NAME=@OTHER: the same picture as another
grab=@pointer
# drawn without smoothing, in whole pixels, as Rivet Retro is
crisp=true
```

The SVG's square (its `width` and `height`) is the cursor's size, and hot spots are in its units, so
they scale with it. A name the theme leaves out is looked for under the name it's an alias of, then in
the desktop's Xcursor theme, then as `default`, and last as Rivet's own arrow, so the pointer is never
invisible. Files over 512 KB are skipped. SVGs are drawn by resvg with no text and
no outside pictures. Draw words as paths.

The theme runs nothing, so it needs no `program=` and no permissions. It's listed in the picker as
soon as the plugin is installed, and choosing it is what turns it on: the plugin's switch on the
Plugins page doesn't gate it.

## On every desktop: `rivet-cursors`

Rivet's themes, and plugins', can be installed as ordinary cursor themes, for apps that load their
own cursor (GTK 3, X11 programs) and for other desktops (GNOME, KDE Plasma, niri, Hyprland, Sway).
`crates/rivet-cursor/src/export.rs` writes them and the `rivet-cursors` program runs it:

```sh
rivet-cursors install                   # Rivet's three, in ~/.local/share/icons
rivet-cursors install rivet-retro --accent e66100
rivet-cursors install all --system      # with the plugins' themes, in /usr/share/icons (sudo)
rivet-cursors remove                    # takes away what it installed
rivet-cursors list
```

Each theme is one folder, `Rivet-Modern`, `Rivet-Retro`, `Rivet-Glass` (`PLUGIN-ID` for a plugin's),
holding:

- **An Xcursor theme**: `index.theme` and `cursors/`, one file per shape drawn at 24, 32, 48, 64 and
  96 pixels (every frame of the busy ring), and X's old names as links to the CSS ones. GTK, Qt,
  libXcursor and the compositors that read Xcursor themes find it there.
- **A hyprcursor theme**: `manifest.hl` and `hyprcursors/`, one `.hlc` per shape, a zip of its
  `meta.hl` and pictures. The pictures are the SVGs themselves, which Hyprland draws at any size, except
  Retro's, which are PNGs at the same five sizes, so it keeps its whole pixels. The old names are
  `define_override` lines. `--no-hyprcursor` leaves it out.

Both formats are written here from their documentation, with no tool of theirs: the Xcursor file
format, and hyprcursor's (`hyprcursor-util` is only needed to make one by hand). The zips and PNGs are
stored, not compressed. A theme folder is 3 to 7 MB. `index.theme`'s `X-Rivet-Cursor=ID` line marks a
folder as written here: Rivet Shell's picker lists it as the theme itself rather than as one of the
system's, and `install` and `remove` never touch a folder without it.

An installed theme can't follow the desktop's accent, so Retro's shadow and the busy ring are in
Rivet Shell's default orange, or the color `--accent` names.

`softcore install` (which Rivet Manager and rivetctl run) installs Rivet's three in
`~/.local/share/icons`, and `softcore install --system` in `/usr/share/icons` (`/usr/local/share` isn't
where Xcursor looks). `softcore uninstall` takes them away. On Arch, a Softcore release with
`rivet-cursors` makes a second package from the same build, `rivet-cursors`, with the program and the
three themes in `/usr/share/icons` (`utilities/lib/arch.sh`).

What Softcore starts gets `XCURSOR_THEME` and `XCURSOR_SIZE` for the theme in use when it's installed
as one: `Rivet-Retro` while Retro is the style, a plugin's folder, or an Xcursor theme chosen by name.
So GTK 3 and X11 programs show the same cursor as the rest. With `cursor_theme=system`, or a theme
that isn't installed, they're left as they were, and `env.XCURSOR_THEME` in Softcore's settings
wins. A program keeps the theme it started with: changing the style reaches the ones started after.

To use one elsewhere, pick it in the desktop's settings, or set `XCURSOR_THEME=Rivet-Modern`, plus
`HYPRCURSOR_THEME=Rivet-Modern` on Hyprland.

## Its own download, beside Softcore or Arch's package

`rivet-cursors` has releases of its own (`rivet-cursors-vX.Y.Z`, alpha), so Rivet Manager and
rivetctl install, update and remove the program in `~/.local/bin`, with no root.

- **With Softcore.** `softcore install` installs Rivet's three themes in the same folders, and
  writes them the same way, so whichever ran last wins. `softcore uninstall` and `rivet-cursors
  remove` each take them away.
- **With the Arch package.** A `rivet-cursors` in `/usr/bin` is listed as installed by the system's
  packages, and Rivet Manager leaves it alone instead of installing a second copy. The package
  from Softcore 0.6.0 and older has no `--version`, so it's listed with no version. Themes that
  `rivet-cursors install` writes in `~/.local/share/icons` take priority over the package's in
  `/usr/share/icons`. Don't run `--system` beside the package: it writes over the package's files.
- **Removing it** leaves installed themes where they are. Run `rivet-cursors remove` first.

## Follow-ups

- **The plugins list and Manager.** `rivetsoft/plugins`' check (`scripts/lib/apps.mjs`) and
  `rivet-install`'s `plugins::APPS` (Manager's Plugins view and `rivetctl plugin`) know only `notes`,
  `edit` and `files`. Both need `softcore`, and the check needs `cursor` among its kinds (a name and a
  folder inside the plugin), before a cursor theme can be listed and installed from there. Until then,
  a theme installs by copying its folder into `~/.local/share/rivet-plugins/`.
- **`rivet-desktop` on Arch** should depend on `rivet-cursors` once a Softcore release has it.
- **Following the accent.** Softcore could write the installed theme again when the accent changes,
  so Retro's shadow matches in GTK 3 and X11 programs too.
