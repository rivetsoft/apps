# Changelog

## 0.3.0

Rivet Color gets Preferences, so it can finally pick a look for itself.

- **Preferences** (Ctrl+, or Edit, Preferences) has Appearance (style, light or dark, accent and text size), Keyboard and About pages, like the other Rivet apps. Before, Rivet Color always followed the desktop's look.
- **The menus** are in a menu button at the right end of the toolbar, and in a menu bar when View, Menu Bar (Ctrl+M) is on. On Rivet Shell they show on the panel. A swatch's right-click menu looks like every other app's.
- **Clearing the history, deleting a palette and renaming one** ask in the same dialogs as the other apps. Return never confirms clearing or deleting.
- **The status bar** shows what's happening while you pick from the screen, and messages go away on their own once something is done.
- **The side panel** is as wide as other apps' side panels.
- **Ctrl+Q and Ctrl+W** close the window.
- **After a crash**, the next start says so.
- **The top bar in a narrow window** leaves out the "Copy as" label when the color code field needs the room, rather than drawing it over the field.
- **The palette's buttons** (Add Color, Rename, Delete, New Palette) move to a row of their own when there's no room beside the palette's name, rather than running over it.
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.

## 0.2.0

- **Modern or Retro**: Rivet Color follows the desktop's style, chosen in Rivet Shell's settings.
  Retro draws the big swatch, every swatch, the sliders, the contrast chips and menus with square 4
  px corners, quiet ink outlines and hard shadows, as on Rivet's website, with full ink for what you
  choose, press or point at. Section headings sit on tags. For full ink everywhere, set Retro to
  Loud on the Appearance page of Rivet Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
  The Hue, Saturation and Lightness sliders also move with the arrow keys.
- **Copying a color works.** Before, Rivet Color said Copied but nothing reached the clipboard when you copied from its window.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.1.1

- The window no longer redraws itself every second while you leave it alone; a color picked
  from the panel still shows in its history within a second.

## 0.1.0

The first version.

- **Rivet Color, a new app**: pick a color from anywhere on the screen and it's copied, in
  hex, RGB, HSL or OKLCH, whichever you chose last.
- **A loupe while you pick**: the screen holds still and a loupe beside the pointer shows the
  pixels around it enlarged, with the color's code under them. Scroll to zoom, and use the
  arrow keys to move one pixel at a time.
- **What goes with a color**: its tints and shades, and its complementary, analogous,
  triadic, split complementary and square harmonies. Click any of them to look at it instead.
- **Contrast**: how readable the color is as text on white and on black, with its WCAG grade.
- **Adjust** a color with hue, saturation and lightness sliders, or type or paste one in any
  format.
- **History**: the colors you pick and copy are kept, the latest first.
- **Palettes**: keep colors together and name them. They're saved as GIMP palettes, which
  GIMP, Inkscape and Krita open too. Your desktop's own colors are there as a palette.
- **In Rivet Shell**: the Color plugin puts the color picked last on the panel. Its menu picks
  a new one and copies recent ones, and a middle-click picks. In the launcher, `@color` lists
  your history and palettes, and `@color` with a color typed after it copies that color in
  your format.
- **`rivet-color pick`** picks and copies with no window, for a key binding (Super+P, say), and a
  notification shows what was copied.
