# Changelog

## 0.6.0

- **Your comments stay put.** Rivet Color keeps the comments and blank lines you write in its settings file when it saves. Saving used to throw them out.
- **Tools for AI assistants.** An AI app can convert a color, check contrast, list shades and matching colors, read your history and palettes, save a color in a palette, and start the color picker for you. The new AI Tools page in Preferences has a switch for each tool, and a change asks you first. The command is `rivet-color mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-color mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- **No false crash window.** Rivet Color no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-color --help | true`.

## 0.5.2

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- In Japanese and Chinese, the keys in a button's tooltip sit in full-width brackets, as they already did in Calendar, Cinema and Reader.
- In Aged Beige, what the pointer is on shows again: a tab's close button and the rows of pop-up lists and side panels were drawn in the window's own color under the pointer, so nothing stood out.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.

## 0.5.1

Aged Beige selections you can actually read. A color picker really should.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.

## 0.5.0

The loupe stopped living in Retro. It dresses for whatever style you're in.

- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **The loupe dresses like the rest of your desktop.** It was stuck in Retro. In Modern it's a rounded square with a soft shadow, and in Glass it's a round lens with a frosted rim; both write the code in your desktop's font. Retro keeps its hard shadow and pixel letters.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- In Aged Beige the loupe is the style's own: a square raised in two-tone bevels, the pixels sunk into it, and the code on a band that fades from deep blue to teal, with no shadow.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.4.0

Six more languages to argue about teal in, plus Glass and keys you can change.

- **Rivet Color speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese**, in the window, on the command line and in its Rivet Shell plugin. It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them.
- **Contrast ratios are written your language's way** ("4,5:1" in German and French).
- **A FreeBSD download (alpha).** Releases now carry an x86_64 archive for FreeBSD 15 beside the Linux downloads, with the same `install.sh`.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus and tooltips show the keys you chose.
- **Quick Actions** (Ctrl+Shift+P) runs any action by its name, and F1 or Ctrl+? opens the Keyboard page.
- The Keyboard page shows Ctrl+V, which shows a color code pasted in, and the arrow keys that move a slider.
- Keys no longer fire with an extra Shift or Alt held, and letters follow your keyboard layout.
- Preferences' headings in the Retro style show their letters again, where they showed boxes.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.

## 0.3.1

- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.
- Buttons, the color code field and the drop-downs are full size and match the other apps, in Modern and Retro.
- The harmonies sit in two columns when there's room, the swatches beside them line up, and the color's contrast reads on two lines, so the window fills out evenly.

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
