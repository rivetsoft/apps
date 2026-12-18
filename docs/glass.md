# Glass

Glass is the third desktop style, beside Modern and Retro. Its surfaces are see-through: what is
behind a window or a shell surface shows through, blurred by the compositor, under a tinted layer
that keeps text readable, with a light edge around each surface. The code is
`crates/rivet-look/src/glass.rs`.

## Its controls

Glass draws its controls in light, where Retro draws them in ink. Buttons are clear capsules edged
in light: at rest on dark glass a lip of light runs along their top, under the pointer a halo of
light glows around them, and a press puts the light out. The main button (`widgets::primary`) and
chosen ones are the accent, as see-through as their words allow. Quiet buttons
(`widgets::quiet`, and those egui hides at rest) stay clear until pointed at. A tag
(`widgets::tag`) is a capsule outlined in its own color over a faint wash of it. Dividers and
edges are drawn in light, and corners are rounder than Modern's: 8 for rows, 16 for cards and
bars, 22 for big surfaces. All of it is rivet-look's one button provider (`theme.rs`), which
hands Glass's buttons to `glass::button`, so no app draws them itself. A control's fill is held
to the same rule as a surface's: its words read at 4.5 to 1 over the lightest and darkest
backdrop that can show through, with the light drawn round it counted in.

## The look file

The desktop's choice is in `~/.config/rivet/look`, the key=value file Modern and Retro already
use. Two lines are Glass's:

```
style=glass
glass=clarity=40;blur=8;tint=neutral;edge=35;content=off;sheen=off;reduce=off
```

`style=glass` picks the style for the desktop. An app's own settings file may say `style=glass`
too, and then that app alone is drawn in Glass.

`glass=` holds the adjustments, as `key=value` pairs split by `;`. A key left out takes its
default, unknown keys and bad values are skipped, and numbers are held to their range, so an old
program reads a newer line. The adjustments are the desktop's: every window drawn in Glass uses
them, whether the desktop chose Glass or only that app did. Rivet Shell's Appearance page and
every app's Style card write the line; the other lines of the file are kept as they are.

| Key | Values | Default | What it does |
| --- | --- | --- | --- |
| `clarity` | 0 to 100 | 40 | How much shows through. 0 is solid; 100 is as clear as the text on each surface allows. |
| `blur` | 1 to 10 | 8 | How soft what shows through is. The compositor's blur strength. |
| `tint` | `neutral`, `accent`, `wallpaper` | `neutral` | What colors the glass: the theme's surfaces, the accent mixed in, or the theme's surfaces with the colors behind raised by the compositor (Neutral where it can't). |
| `edge` | 0 to 100 | 35 | The light edge round each surface, from a faint hairline up. |
| `content` | `on`, `off` | `off` | Lists, text and fields are glass too, not only the frame round them. |
| `sheen` | `on`, `off` | `off` | A soft light down from the top of each of Rivet Shell's panels and pop-ups. Only the Shell's Appearance page shows it. |
| `reduce` | `on`, `off` | `off` | Reduce transparency: surfaces stay nearly solid, keeping Glass's edge and tint. |

`on` also reads `true`, `yes` and `1`; `off` reads `false`, `no` and `0`.

## Text always reads

How solid a surface is never goes below what keeps its text at 4.5 to 1 over the worst backdrop
it can have (`glass::floor`). Clarity runs from solid to that floor, and each kind of surface
gets a share of it: the frame round an app all of it, pop-ups, menus and windows inside an app
60% (they carry the most text), and content 50% when `content=on`.

The worst backdrop is white under dark glass and black under light glass, unless the compositor
squeezes the blurred backdrop into a band of lightness: 0 to 50% under dark glass and 75 to 100%
under light glass (`BAND_DARK`, `BAND_LIGHT`). A compositor that does says so by setting
`RIVET_GLASS_BAND=1` in its clients' environment, and then the band's edge is the worst
backdrop, so surfaces can be much clearer. Softcore will do this; other compositors blur without
banding.

High contrast turns Glass back into solid Modern. A terminal's own colors are never glass.

## The window

A window is see-through only when it opens in Glass (`rivet_kit::glass::see_through` and
`rivet_kit::glass::clear`, which every app's window uses). A window opened solid stays solid
until it is opened again, and Glass's surfaces are drawn solid in it.

In a see-through window on Wayland, `rivet_kit::glass` asks the compositor to blur what is
behind it through the ext-background-effect protocol (Softcore, Hyprland, niri 26.04 and KWin 6.7 or later speak
it), and passes the answer to `glass::set_blurs`. Where nothing is blurred (another compositor,
or X11), surfaces stay nearly solid (92%), and the Style card says so in one line.

## Rivet Shell

The Shell's panels, dock, pop-ups and widgets are glass over what the compositor blurs behind
them, through the Shell's own blur request and its Blur setting. With Blur off, or a compositor
that can't blur, they stay nearly solid. Each surface gets a light edge along its top (and Sheen
when it's on). A profile from Import / Export carries the `glass=` line with the style, and Undo puts it back.

## The lock screen and Rivet Greeter

In Glass, the Modern layouts' cards are see-through over the screen's own wallpaper
(`glass::alpha_over`): clear as far as Clarity and their text allow when the wallpaper is
blurred (Rivet Shell's "Blur the wallpaper"), nearly solid when it's sharp, and solid with high
contrast. The look file a session leaves for the Greeter carries the `glass=` line
(`rivet_lockscreen::KEYS`).

## Checks and screenshots

| Variable | What it does |
| --- | --- |
| `RIVET_STYLE=glass` | Draw in Glass. |
| `RIVET_GLASS=...` | The adjustments, in the `glass=` line's form, instead of the look file's. |
| `RIVET_GLASS_BAND=1` | As under a compositor that bands. |
| `RIVET_GLASS_BLUR=0` or `1` | What is behind the window shows unblurred, or blurred. |
| `RIVET_SHOT_BACKDROP=wall.png` | Draw a screenshot over this wallpaper, blurred, as a compositor shows it. |
| `RIVET_SHOT_BACKDROP_SCREEN=WxH` | The screen the wallpaper covers, in points (1920x1080). |
| `RIVET_SHOT_BACKDROP_AT=X,Y` | Where the window's corner is on that screen (0,0). |
| `RIVET_GLASS_NOBLUR=1` | Show the wallpaper behind without blurring it. |
