# Aged Beige

Aged Beige is the fourth desktop style, beside Modern, Retro and Glass: an homage to the desktops
of the late 1990s. Light is warm putty beige, a little yellowed, with two-tone bevels, sunken
wells for fields and lists, square buttons that press in and title bars that run from deep blue to
teal. Dark is charcoal and black with a soft gloss on title bars and buttons and a warm orange
accent, still with crisp bevels. The code is `crates/rivet-look/src/beige.rs`.

Everything is drawn here for Rivet: the colors, bevels, title bars, cursors and icon tiles are our
own, in the era's spirit. No other desktop's palette, pictures, fonts or icons are copied.

## The look file

`style=beige` in `~/.config/rivet/look`, as the other styles are chosen. `RIVET_STYLE=beige` forces
it for screenshots and checks. It has no adjustments of its own; light or dark follows the
desktop as in every style.

## Colors

The style keeps its own faces and wells whatever the palette says, and takes only the accent.
Rivet's stock blue gives way to the style's own: a deep blue on light (`beige::NAVY`), a warm
orange on dark (`beige::ORANGE`). Any other accent the person picked is kept, and the light title
bar then runs from a deep shade of it to a light one.

| | Light | Dark |
| --- | --- | --- |
| Face (buttons, bars, menus, windows) | `#d4ccb4` | `#2a2b2f` |
| Highlight, light edge | `#fffbf0`, `#e8e1cd` | `#616369`, `#3d3f45` |
| Shadow, dark edge | `#8f8672`, `#24201a` | `#141518`, `#000000` |
| Well (fields, lists) | `#fffcf3` | `#17181b` |
| Text, secondary text | `#1a1710`, `#5a5444` | `#ecebe6`, `#aeaca4` |
| Title bar | `#14206e` to `#2b8a88`, left to right | `#4a4c53` to `#0e0f11`, top to bottom, glossed, with a line of the accent |

Text reads at 7 to 1 on every surface, secondary text at 4.5 to 1 (a test holds both).

## Bevels

A bevel is rings of one pixel, each lit on the top and left and dark on the bottom and right
(`Bevel::rings`): `Raised` for a button, `Pressed` while it's held, `Sunken` for fields, lists,
check boxes and radio buttons, `Window` for windows, menus and dialogs, `Thin` and `ThinSunken`
for tool buttons under the pointer, and `Default` for the button Return presses. The dark look adds
its gloss to raised buttons.

A frame asks for one with `beige::stroke(bevel, &colors)`: an edge as wide as the bevel with a tiny
fraction on its width that names it. The `Bevels` plugin, which `theme::apply` adds to every
window in Aged Beige, turns each such edge into the bevel as the window's shapes go out. So egui's
own check boxes, radio buttons, drop-downs, menus and windows get bevels with nothing drawing them
by hand: the theme puts the sunken edge on `widgets.*.bg_stroke` and the window edge on
`window_stroke`. An edge the plugin can't turn (a plain line) is drawn one pixel wide in the shadow
color. Dividers (`noninteractive.bg_stroke`) stay plain lines.

To paint one by hand: `beige::paint` (the rings only) or `beige::paint_filled` (a fill, the gloss
on dark, then the rings), with the colors from `beige::of(ui.visuals())`.

## Controls

- Buttons (rivet-look's one button provider in `theme.rs`): square, raised on the face, pressed in
  while held with their words a pixel down and right. The main button (`widgets::primary`) is the
  accent inside a dark line. Quiet buttons rise a pixel under the pointer; in a menu they light up
  in the accent. Chosen buttons stay pressed in, filled in the accent.
- Fields: sunk into the face on the well color.
- Check boxes and radio buttons: wells with a tick or a dot. `widgets::paint_check` draws the same.
- Switches (`widgets::switch`): a sunken slot with a raised square knob.
- Choices (`widgets::segmented`): a row of buttons, the chosen one held in and filled in the accent.
- Progress bars: a well filled with blocks of the accent.
- Sound meters (`widgets::level`): a well filled in the accent up to the level.
- Scroll bars: 16 across, a stippled track, a raised thumb and a button with an arrow at each end.
  egui still scrolls by the track; the buttons are drawn over its ends.
- The keyboard's focus is a dotted rectangle just inside the control.
- Selection (list rows, menus, text) is the accent filled solid, with its text in `theme::on`.
  Drawing written for the other styles' light tint keeps the normal text, so as a window's shapes
  go out `beige::onto_accent` turns gray text, lines and symbolic icons that land on the accent to
  the selection's own colors (4.5 to 1 for text, 3 to 1 for symbols). Colored marks and full-color
  pictures stay as they are. Code that knows better uses `theme::selected_text`, `selected_weak`
  and `weak_on` itself.
- A selected file in Files, on dark: its icon sits in a small sunken well, so an icon tinted in the
  accent still reads on the solid selection.
- Corners are square everywhere (`theme::r_*` give 0), and words are set half a point smaller.

## Title bars

`beige::paint_title(painter, rect, &colors, active)` paints a title bar and gives the color for its
title; `beige::paint_title_button` paints its square buttons. In-app windows (`windows::show`)
use them, and so does the title bar every Rivet bar shares (`decor`): Aged Beige's bar is the fading
band inside a rim of the face, the title bold at the left beside the app's icon, and its buttons are
`decor::Look::Bevels` (`bar_look=bevels`), square raised buttons a little wider than tall that press
in. That's Softcore's bar and an app's own. Softcore's borders are square, the focused window's in
the title bar's color and the others' in the face's.

## Rivet Shell's panel and dock

Rivet Shell draws its panel as a taskbar of the era (`apps/rivet-shell/src/chrome.rs`): the bar and
the dock stand on the window bevel, square whatever corner radius the panel's look asks for. The
launcher is a raised button that presses in, the workspaces are taskbar buttons with the one in
view held in on the light face, and the focused window's title is its own button, held in. The tray
and the clock sit in thin sunken wells, and grips stand beside the launcher and the workspaces.
Under the pointer an item rises a pixel; while its pop-up is open it is pressed in. The dark look
adds the gloss to raised buttons and a line of the accent along the panel's side facing the screen.

## Elsewhere

- Cursors: `rivet-beige` (docs/cursors.md).
- Dynamic icons: the `block` shape and `bevel` finish (docs/dynamic-icons.md).
- App icons: the Modern pictures. The lock screen: Modern's layouts.

## For other threads

Rivet Shell's panels and the settings pages can be drawn in it from these: `Style::Beige`,
`style::beige(ctx)` and `theme::beige_drawn()` to ask, `beige::of` and `beige::colors` for the
colors, `beige::stroke` on a frame for a bevel or `beige::paint_filled` to paint one, `paint_title`
and `paint_title_button` for title bars, `paint_focus`, `paint_check` and `paint_arrow`.

## What it doesn't do yet

- A bitmap-style font: the style uses the system's UI font, half a point smaller. A free font
  could be bundled later, with its license in every package.
- Rivet Shell's settings pages keep Modern's drawing until they take these hooks.
- Softcore's window borders are one color, not bevels.
