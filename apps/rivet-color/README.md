# Rivet Color

<!-- copy:lead -->
**Grab that hue.** Pick a color from anywhere on the screen with a loupe and it's copied, in hex, RGB, HSL or OKLCH. Then see its shades, what goes with it and how readable it is, and keep it in a palette.
<!-- /copy:lead -->

![Rivet Color with a picked color, its shades and harmonies](../../docs/screenshots/rivet-color-wide.png)

- **Pick from Screen** (or P) takes the color under the next click and copies it.
- The color in **hex, RGB, HSL and OKLCH**: click one to copy it. **Copy as** sets the format
  copies use everywhere (the window, the panel, `rivet-color pick`).
- **Shades**: five tints and five shades, even steps in how light they look.
- **Harmonies**: complementary, analogous, triadic, split complementary and square, turned in
  OKLCH so the colors look as light as the one they start from.
- **Contrast** on white and black, with the WCAG grade.
- **History** of the colors picked and copied, and **palettes**. Right-click any swatch to
  copy it, add it to a palette or remove it.

> **Alpha.** Rivet Color is young: things may still change or break, and its releases are
> pre-releases ([every version](https://rivetsoft.org/releases/?app=color)).

## Install

Download `Rivet_Color-0.1.0-x86_64.AppImage` from the Rivet Color release on the
[Releases page](https://github.com/rivetsoft/apps/releases) (tag `rivet-color-v0.1.0`), make it
executable (`chmod +x`) and run it. Or download `rivet-color-0.1.0-x86_64-linux.tar.gz`, then:

```sh
tar xzf rivet-color-0.1.0-x86_64-linux.tar.gz
cd rivet-color-0.1.0-x86_64-linux
./install.sh          # rivet-color in ~/.local/bin, and Rivet Color in your app launcher
```

[Rivet Manager](../rivet-manager/README.md) can install and update it for you too. The program
is linked against glibc 2.31, so it doesn't need a recent system.

## Picking

Where the screen can be captured (niri, Hyprland, Sway and other compositors with layer-shell,
with `grim` installed), Rivet Color shows its own picker: the screen held still, with a loupe
beside the pointer showing the pixels around it enlarged and the color's code under them, in
your desktop's style: Modern, Retro, Glass or Aged Beige.
Click or Enter picks; Escape or a right-click stops; the wheel zooms; arrow keys move one
pixel, ten with Shift.

![The loupe in Modern, Retro, Glass and Aged Beige](../../docs/screenshots/rivet-color-loupes-wide.png)

Elsewhere it asks what can:

| Where | What picks |
| --- | --- |
| niri without grim | niri's own picker (`niri msg pick-color`) |
| anywhere hyprpicker is installed | `hyprpicker` |
| compositors that let programs read the screen, with `slurp` | `slurp` chooses the point, `grim` reads it |
| GNOME, KDE | the desktop's picker (xdg-desktop-portal) |

Copying from the panel or `rivet-color pick` uses `wl-copy` (wl-clipboard).

## In Rivet Shell

Turn on **Color** in Settings, Plugins, then add its item to a panel. The item shows the color
picked last. Click it for Pick a Color and the recent colors (click one to copy it);
middle-click picks straight away; right-click opens Rivet Color. In the launcher, `@color`
lists the history and palettes, and `@color #d53f8c` (or `rgb(…)`, `hsl(…)`, `oklch(…)`)
copies that color in the format chosen.

For a key binding, bind `rivet-color pick`: it picks, copies, keeps the color in the history
and prints it.

## AI tools

AI assistants can use Rivet Color to convert a color, check contrast, list shades and matching
colors, read the history and palettes, save a color in a palette, and start the color picker for
you. The command is `rivet-color mcp`, a tool server that speaks MCP over standard input and output.
With Ask first on, which is the default, your AI app asks you before a color is saved or the picker
starts.

`rivet-color mcp --all` also offers the tools of your other Rivetsoft apps that have them. The AI
Tools page in Preferences has a switch for each tool and for Ask first, and it copies the lines your
AI app's settings need.

## Files

| File | What |
| --- | --- |
| `~/.local/share/rivet-color/history` | The history, a `#rrggbb` a line, the latest first |
| `~/.local/share/rivet-color/palettes/*.gpl` | Palettes, in GIMP's format |
| `~/.config/rivet-color/settings` | `format=hex`, `rgb`, `hsl` or `oklch` |

## Building

```sh
cargo build -p rivet-color
utilities/rivet-dev install color               # into ~/.local/bin and the app launcher
target/debug/rivet-color --screenshot out.png   # RIVET_COLOR_SCENE=empty|desktop|copied|delete|loupe, RIVET_COLOR_THEME=light|dark, RIVET_COLOR_PREFS=appearance|keyboard|about
```
