# Dynamic icons

Rivet's own icon theme, drawn in the desktop's colors: installed apps' icons framed on matching
tiles, and folders, the trash and the common file types drawn to match. It's written out as an
ordinary freedesktop icon theme of scalable SVGs, `Rivet-Dynamic` in `~/.local/share/icons`, so
GTK, Qt and Rivet's apps read it like any other. Names it doesn't draw (toolbar and menu icons)
come from the themes it inherits.

`crates/rivet-icons` draws it, with no interface. Rivet Shell's Appearance page turns it on and
picks how it looks; the `rivet-icons` program writes it on any desktop.

## What it draws

| Part | Names | How |
| --- | --- | --- |
| Apps | every `Icon=` name of the installed `.desktop` entries | The app's own picture, found in the theme in use before (or `inherits=`), then Adwaita and hicolor, framed on the tile. Rivet's apps use their Modern picture, or their Retro one in Retro. An icon given as a path is skipped: programs read it from there, never from a theme. |
| Folders and places | `folder`, `folder-open`, `user-home`, `user-desktop`, the XDG folders (`folder-documents`, `folder-download`, `folder-music`, `folder-pictures`, `folder-videos`, `folder-templates`, `folder-publicshare`), `folder-remote`, `user-trash`, `user-trash-full`, `network-workgroup`, `network-server` | Drawn here, with Rivet's own marks. |
| Folder colors | `folder-red`, `-orange`, `-yellow`, `-green`, `-teal`, `-cyan`, `-blue`, `-violet`, `-magenta`, `-pink`, `-brown`, `-grey`/`-gray`, each with `-open` | For file managers that let a folder be colored. Each hue is drawn at the accent's strength, so they sit with the theme. |
| File types | the generic names (`text-x-generic`, `image-x-generic`, `audio-x-generic`, `video-x-generic`, `package-x-generic`, `x-office-*`, `font-x-generic`, `application-x-executable`…) and the common specific ones (`application-pdf`, `image-png`, `application-zip`, `text-x-python`…) | One drawing per kind; the specific names are links to it. |

Everything is drawn on a square of 128 units with only what every SVG reader draws: no filters,
masks or clip paths. A soft shadow is a few see-through copies of a shape and a lit edge is a stroke
inside it, so librsvg (GTK), Qt SVG and resvg (Rivet) all show the same picture. An app whose icon is
a PNG keeps it as a PNG inside the SVG.

## The choices

Each choice follows the desktop's style until one is picked ("Match style").

| Choice | Values | Modern | Retro | Glass | Aged Beige |
| --- | --- | --- | --- | --- | --- |
| Shape (`shape`) | `squircle`, `circle`, `rounded`, `square`, `block` (sharp corners) | squircle | square | circle | block |
| Finish (`finish`) | `flat`, `shaded`, `rim` (a lit edge), `raised` (depth and a soft shadow), `ink` (an ink outline and a hard shadow, as Retro draws), `bevel` (two-tone edges, light on the top and left) | shaded | ink | rim | bevel |
| Strength (`strength`) | 0 to 1: how strong the finish is | 0.5 | 0.5 | 0.6 | 0.5 |
| Tile color (`tiles`) | `theme` (the accent), `logo` (the app's own: the plate its picture is drawn on, else a tone of its main color), `ring` (a quiet tile with a ring in the app's color) | theme | theme | theme | theme |
| App icons (`apps`) | `color` (the picture as it is), `tinted` (in two tones of the tile's color, its darkest and lightest parts stretched apart so it reads) | color | color | color | color |
| Folders and files (`folders`) | `standard` (on the tile, with a mark), `color` (folders and pages in color, each file type in its own hue) | color | color | standard | color |

Glass's tiles are see-through, with the apps' own pictures on them. An app's picture is sized by
what shows on it, not its canvas: about three quarters of the tile, nearly all of it when the picture
is drawn on a plate of its own, always inside the tile's shape, and centered on what shows. Ring
tiles keep a smaller picture, so the ring has room. One-color glyphs (`themed`, `monochrome`,
`glass`) were dropped: most apps have no symbolic icon, and a full-color icon made one color is
mostly a blank blob. A settings file that names one of them is read as `color`.

The choices are kept in `~/.config/rivet-icons/settings` (`key=value` lines, `match` for a choice
that follows the style), with `on=true` while the theme is in use, `inherits=` for other themes
to take the rest from, and `before=`, the icon theme in use before it.

## The colors, and drawing it again

The colors are `rivet-look`'s live palette: a scheme or accent chosen in Rivet Shell (its
`palette.css`), or the colors matugen and other generators write from the wallpaper. The accent is
the tile; the window's background and text make the quiet tiles; Retro's ink is `rivet_look::ink`.

While it's on, Rivet Shell looks every two seconds at the colors, the style, the choices and the
installed apps (`rivet_icons::follow`, on a thread of its own), and draws the theme again once a
change has held for two looks, so a wallpaper's burst of new color files draws it once. A theme
is drawn into a new folder beside the old one and swapped in with two renames, so nothing reads it
half written, and a folder named `Rivet-Dynamic` that this didn't write (no `X-Rivet-Icons=` line in
its `index.theme`) is never touched. About 100 apps and 270 folders and files take a fifth of a
second and 32 MB.

Turning it on makes it the desktop's icon theme: GNOME's `icon-theme` setting (running GTK apps
follow it), `gtk-icon-theme-name` in GTK 3's and GTK 4's `settings.ini`, and KDE's, qt6ct's and
qt5ct's where they're used. Turning it off puts back the theme that was in use before. Rivet's apps
notice a theme drawn again in place: `rivet_look::icons::IconTheme` looks at its `index.theme`'s
date at most once a second and reads the theme again when it changed. GTK reads a theme folder
again when its date changes.

## On any desktop: `rivet-icons`

```sh
rivet-icons install                       # draw it once, in the desktop's colors
rivet-icons install --style retro --apps tinted --accent e66100 --use
rivet-icons follow --use                  # draw it again whenever the colors change
rivet-icons remove
```

The options are the choices above (`--shape`, `--finish`, `--strength 0-100`, `--tiles`, `--apps`,
`--folders`), `--style`, `--accent RRGGBB`, `--dark` or `--light`, `--inherits LIST`, `--config
FILE` (choices from a settings file, the options laid over it), `--to DIR` and `--use`, which makes
it the desktop's icon theme.

`cargo run -p rivet-icons --example sheet -- OUT.png retro "Gruvbox Light"` draws a comparison sheet
of every choice.

## Packaging

`rivet-icons` is a program of its own, built from the workspace like `rivet-cursors`. Rivet Shell
links the crate, so the Shell needs nothing installed to use it. On Arch, a Rivet Shell release with
`rivet-icons` makes a second package from the same build, `rivet-icons`, with the program and this
page (`utilities/lib/arch.sh`). It installs nothing in `/usr/share/icons`: the theme is drawn on
each computer, from its apps and colors.

## Its own download, beside the Shell or Arch's package

`rivet-icons` has releases of its own (`rivet-icons-vX.Y.Z`, alpha), so Rivet Manager and rivet-tui
install, update and remove it in `~/.local/bin`, with no root.

- **With Rivet Shell.** The Shell draws the theme itself and installs no `rivet-icons` program, so
  there is no file to clash over. Both write the same `Rivet-Dynamic` folder from the same choices.
  Turn Dynamic icons on in the Shell or run `rivet-icons follow`, not both: with different options
  or versions they draw over each other.
- **With the Arch package.** A `rivet-icons` in `/usr/bin` is listed as installed by the system's
  packages, and Rivet Manager leaves it alone instead of installing a second copy. If both exist
  (the package came later), the one in `~/.local/bin` usually comes first on `PATH`; remove it with
  `rivet-tui remove rivet-icons` to use the package's. The package carries the version the crate had
  in that Shell release.
- **Removing it** leaves a drawn theme where it is. `rivet-icons remove` takes the theme away.

## Follow-ups

- Apps whose icon is a path (`Icon=/opt/…`) keep their own icon.
- Drives and devices (`drive-harddisk`, `drive-removable-media`) come from the inherited themes.
