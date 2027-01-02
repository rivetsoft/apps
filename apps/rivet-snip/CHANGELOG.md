# Changelog

## 0.7.0

- **Your comments stay put.** Rivet Snip keeps the comments and blank lines you write in its settings file while it's closed. Saving used to throw them out.
- **Tools for AI assistants.** An AI app can take a screenshot, start and stop a screen recording, list the ones you have, and open a picture for you to mark up. The new AI Tools page in Preferences has a switch for each tool, and a screenshot or recording asks you first. The command is `rivet-snip mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-snip mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- **No false crash window.** Rivet Snip no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-snip --help | true`.

## 0.6.1

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- In Japanese and Chinese, the keys in a button's tooltip sit in full-width brackets, as they already did in Calendar, Cinema and Reader.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.

## 0.6.0

Records the screen now, sound included, and trims off the part where you went looking for the right window.

- Record the screen, one window or a region you drag, with the microphone, the computer's sound or both, to MP4 or WebM in your Videos folder. A tray icon shows the time and stops it, as does `rivet-snip record --stop`.
- After recording, open the video, copy its path or trim its start and end.

## 0.5.1

Beige selections you can read, so you can scribble with confidence.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.

## 0.5.0

Scribble on your screenshots in Aged Beige, with buttons that glow back.

- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.
- In Aged Beige, text on a selected row or button uses the selection's own color, so it stays readable on the accent.

## 0.4.0

Scribble on your screenshots in six more languages, with keys you can change and a Glass style.

- **Rivet Snip speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them.
- **New screenshots are named in your language**, as your desktop names its own ("Bildschirmfoto vom 2026-12-22 14-05-09.png" in German), and so is a marked-up copy saved beside its picture.
- **A FreeBSD download (alpha).** Releases now carry an x86_64 archive for FreeBSD 15 beside the Linux downloads, with the same `install.sh`.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, the tools' letters too, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus and tooltips show the keys you chose.
- **Quick Actions** (Ctrl+Shift+P) runs any action or picks a tool by its name, and F1 or Ctrl+? opens the Keyboard page.
- Ctrl+Y redoes beside Ctrl+Shift+Z, and the Keyboard page shows it, with Backspace beside Delete for removing a mark.
- Keys no longer fire with an extra Shift or Alt held, so Shift+P no longer picks the Pen, and letters follow your keyboard layout.
- Preferences' headings in the Retro style show their letters again, where they showed boxes.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.

## 0.3.0

Big screenshots welcome: a whole screen, every monitor, every pixel.

- **Full-size screenshots open.** A picture of a whole screen, several monitors, or a HiDPI display is no longer turned away for being too large. Snip opens it at any size, and Copy and Save keep every pixel.
- **Preferences** (Ctrl+, or Edit, Preferences) has Appearance (style, light or dark, accent and text size), Keyboard and About pages, like the other Rivet apps. Your look choices are kept.
- **The menus** are in the menu button at the right end of the toolbar, in place of More, and in a menu bar when View, Menu Bar (Ctrl+M) is on. On Rivet Shell they show on the panel. Close After Copying is in the File menu.
- **The toolbar** has the same buttons, height and chosen-tool look as the other apps, and Undo and Redo use Rivet's own symbols.
- **Closing or opening another picture with marks not copied or saved** asks in the same dialog as the other apps. Return keeps editing; only the Close or Open Another button goes on.
- **Messages** in the bottom bar go away on their own once something is done. Problems stay until they're dismissed.
- **With no picture**, the window shows one Take a Screenshot button; Open is in the File menu and Ctrl+O.
- **Dropping a picture** on the window works on Wayland too, with a highlight while it's over the window.
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.

## 0.2.0

- **The toolbar fits a narrow window**: when the tools and Undo, Redo, Copy, Save and More
  don't fit on one row, the buttons move to a second row instead of being drawn over the
  tools. In a narrower window the tools wrap too. The picture's size at the bottom is left out
  when it would run into the line thicknesses.
- **The file picker works**: Open and Save As open the desktop's own file picker, which
  didn't open before. With no file picker on the desktop, Snip shows one of its own.
- **Modern or Retro**: Rivet Snip follows the desktop's style, chosen in Rivet Shell's settings.
  Retro draws the chosen tool and line thickness, the question asked before closing, the size shown
  while cropping and menus with square 4 px corners, quiet ink outlines and hard shadows, as on
  Rivet's website, with full ink for what you choose, press or point at. The picture sits on an ink
  edge with a hard shadow. For full ink everywhere, set Retro to Loud on the Appearance page of
  Rivet Shell's settings.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.1.1

- An idle window follows desktop color changes right away.

## 0.1.0

- **Rivet Snip, a new app**: clip and mark up a screenshot, then copy or save it. Crop, draw
  arrows, lines, boxes, ovals and freehand, highlight, type text, place numbered steps, and
  blur what shouldn't be read.
- A compositor can hand it the picture it took (`rivet-snip FILE --replace`, or a PNG on
  standard input). On any other desktop `rivet-snip capture` takes the picture itself.
- Marks can be moved, recolored and removed after they are drawn, with Undo and Redo.
