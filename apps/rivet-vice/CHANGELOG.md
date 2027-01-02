# Changelog

## 0.6.0

- **Your comments stay put.** Rivet Vice keeps the comments and blank lines you write in its settings file while it's closed. Saving used to throw them out.
- **Tools for AI assistants.** An AI app can list what is in an archive, extract all or some of it, and make a new one. Extracting never writes over a file, and making or extracting asks you first. The new AI Tools page in Preferences has a switch for each tool. The command is `rivet-vice mcp`.
- **One line for the AI tools in Rivetsoft's apps.** `rivet-vice mcp --all` gives an AI app the tools of each Rivetsoft app on this computer that has them. An AppImage has to have been started once to be found. Each app still follows its own AI Tools switches, and asks before a change or a private read unless you turn that off. Some tools always ask, such as the ones that delete something, run a command or upload files.
- **Copy MCP setup.** The AI Tools page in Preferences copies the lines your AI app's settings need, with the command that works for this copy of the app. Choose this app alone, or Rivetsoft's apps that have AI tools.
- **No false crash window.** Rivet Vice no longer says it closed unexpectedly when its `--help` or `--version` output isn't read, as in `rivet-vice --help | true`.

## 0.5.3

- The style choice in Preferences wraps onto a second row in a narrow window instead of being cut off.
- In Japanese and Chinese, the keys in a button's tooltip sit in full-width brackets, as they already did in Calendar, Cinema and Reader.
- In Aged Beige, the search field is sunk into the window like the style's other fields, where it was a flat box with a soft shadow.
- In Aged Beige, the check boxes and choices in menus and in Quick Actions are the style's own sunken boxes with a tick or a dot, where they were rounded and filled in the accent, and a key in Quick Actions sits in a square frame.
- In Aged Beige, the close button of Preferences rises like the style's other flat buttons when pointed at and presses in while held, where it lit up as a red disc.
- **From Rivetsoft.** The About page in Preferences now says who the app is from.

## 0.5.2

An archive hiding more than 10 GB of surprises now asks before it unpacks.

- Stop now ends unpacking a single compressed file (.gz, .xz, .bz2, .zst, .lz).
- Extract Selected leaves out a path that climbs out of the archive (`../name`).
- An archive that unpacks to more than 10 GB or 100,000 files is stopped, and what it had unpacked is removed; Vice asks before extracting it anyway.
- `rivet-vice --extract-here` and `--extract-to` leave an archive that unpacks to more than 10 GB or 100,000 files, and say so. `--no-limit` extracts it anyway.
- Adding to an archive lays the files out in a folder only you can look in, and a zip entry named like one of unzip's options (`-d`, `-x`) extracts as itself.

## 0.5.1

Aged Beige got legible. Your zip files are unmoved.

- In Aged Beige, whatever is chosen, held in or lit in the accent (tabs, sidebar items, list choices, menu items, toggle buttons) now draws its text and symbols in the selection's own color, so it stays readable on the accent.
- In Aged Beige, the chosen part of a segmented switch is held in and filled in the accent, so it stands out from the others.

## 0.5.0

Unzip in style, specifically a late-90s one.

- **Buttons that matter glow when you point at them.** The main button in a dialog glows in your accent and Delete, Remove and Empty Trash glow red, in Modern, Retro and Glass. The glow fades in quickly and then holds still; with reduced motion it's there at once. The Glowing buttons switch on the Appearance page turns it off across the Rivet apps.
- In Retro, an outlined Delete button no longer shows its shadow through it.
- In Glass, text fields, search boxes and path bars are see-through wells in the glass with a thin lit edge, instead of solid boxes, and the field you're typing in gets a ring in your accent.
- **Aged Beige** is a fourth style beside Modern, Retro and Glass, a nod to late-90s desktops: warm beige windows, beveled buttons that press in, sunken fields, title bars that fade from deep blue to teal and a dotted line around what has the keyboard. Its dark version is charcoal with a soft gloss and an orange accent.
- Under Softcore, Glass's buttons, text fields and tags let more of what's behind the window show through, as clear as the glass around them already was, and their words stay as easy to read.

## 0.4.0

Unpacks in six more languages, and Extract Selected has stopped writing over your files.

- **Rivet Vice speaks Spanish, German, French, Brazilian Portuguese, Japanese and Simplified Chinese.** It follows your system's language (`LANG`), with English for anything not translated yet. The first translations were drafted by machine and are waiting for native speakers to review them.
- **Sizes are written your language's way**, in the list and the status bar.
- The Size column is wide enough for a folder's file count, however long your language writes it.
- **A FreeBSD download (alpha).** Releases now carry an x86_64 archive for FreeBSD 15 beside the Linux downloads, with the same `install.sh`.
- Extract Selected no longer writes over files already in the folder. As with extracting the whole archive, a name that's taken gets a number after it, so both are kept.
- On X11 without libxkbcommon-x11, the app stops at start with the command that installs it, instead of crashing.
- **Your own keys.** Preferences' Keyboard page lists every action with its keys, and any of them can be changed: click a row and press the new keys. Reset puts one back, Reset All puts them all back, and the menus and tooltips show the keys you chose.
- **Quick Actions** (Ctrl+Shift+P) runs any action by its name, and F1 or Ctrl+? opens the Keyboard page.
- Alt+Up goes up a folder beside Backspace, and the new Go menu shows it. Clear Selection (Esc) is in the Edit menu.
- Keys no longer fire with an extra Shift or Alt held, and letters follow your keyboard layout.
- Preferences' headings in the Retro style show their letters again, where they showed boxes.
- **Glass** is a third style beside Modern and Retro: the window shows the desktop behind it, blurred, and Clarity, Blur, Tint and Edge adjust it for every Rivet app. Where the desktop can't blur behind windows, Glass stays mostly solid.
- **Secondary text is easier to read.** Hints, subtitles and other quieter text now reach 4.5 to 1 contrast (WCAG AA) on every surface in Modern and Retro, in light and dark. In dark mode without a desktop color scheme, the main text is brighter too.
- **Retro buttons are stickers now, and labels stop looking like buttons.** A button sits on a hard shadow and sinks into it as you press it, as on the website, with the main one filled in your accent. Labels such as "Alpha" and "Edge" are soft round tags with no outline.
- **Glass has a look of its own, not just Modern you can see through.** Buttons are clear capsules edged in light that glow when you point at them, the main one is your accent, as see-through as its words allow, tags are outlined in their own color, and corners are rounder.
- Files and folders inside an archive show Rivet's own icons, as Rivet Files does, instead of the desktop's icon theme.
- **A tidier About page.** The extra line under what the app does is gone, so Source code sits right below it.
- Tar archives open, and their files can be extracted one by one, where `tar` isn't GNU tar, as on FreeBSD. Before, opening one failed.

## 0.3.0

Rivet Vice dresses like the rest of the family now: your accent, your style, light or dark.

- Show in Files opens the folder in the file manager chosen for folders, else Rivet Files, where away from GNOME and KDE it could open in another app that lists folders.
- Rivet Vice follows your accent color, style and light or dark choice, set in its new Preferences, which also has a Keyboard page and About.
- The menus are in the toolbar's menu button, or on the panel's App Menu in Rivet Shell; the menu bar can be turned on with Ctrl+M.
- Selected rows use the tint and thin accent edge used across Rivet, and the headings, find box, empty window and New Archive dialog match the other apps.
- Messages along the bottom go after 6 seconds; a problem stays, with the archive tool's own words after it.
- Files can be dropped on the window on Wayland too.
- Crash reports are kept on this computer and shown once on the next start.
- **A Modern icon.** The app has a cleaner Modern icon beside its Retro one. The window, About and the launcher show the one for your style and change when it does.

## 0.2.0

- **The file picker works**: Open Archive shows archives in the desktop's own file picker, which
  didn't open before. With no file picker on the desktop, Vice shows one of its own.
- **Modern or Retro**: Rivet Vice follows the desktop's style, chosen in Rivet Shell's settings.
  Retro draws the list's rows and headings, the box shown while dropping files, the quick panel and
  menus with square 4 px corners, quiet ink outlines and hard shadows, as on Rivet's website, with
  full ink for what you choose, press or point at. For full ink everywhere, set Retro to Loud on the
  Appearance page of Rivet Shell's settings.
- **Looks like Rivet Files**: the toolbar has Rivet Files' icon buttons, each with a tooltip,
  and its location bar with a button for each folder. The list shows each file's type icon and
  a Type column, and selected rows look the way they do in Rivet Files. With no archive open,
  the window says to open one or drop one, with buttons for both.
- **Add to an archive**: Add puts files into the folder shown in a zip, 7z or tar archive, and
  files dropped on such an archive go in too. A name already in the archive gets a number after
  it, so nothing is written over.
- **Find and sort**: Ctrl+F finds names anywhere in the archive, and the sort button sorts by
  name, size, type or date, either way round. Ctrl+N makes a new archive of files, Ctrl+E
  extracts everything, and a row's right-click menu extracts it.
- **Screen readers and the keyboard**: Orca and other screen readers can read the window's
  buttons, menus, check boxes and text fields, and Tab shows a ring around the control that has
  the keyboard. Shift+F10 opens the right-click menu of the control that has the keyboard.
  With higher contrast or less motion asked for in the desktop's settings, edges and secondary
  text get stronger and animations stop. In the file list, the arrow keys select the row they reach and Enter opens a folder.
- New Archive and the other windows inside Rivet Vice stand out from the app behind them in every color scheme.
- **Copy and paste work in Rivet Vice's text fields.** Before, Ctrl+C and Ctrl+V did nothing there.
- **Right-click to copy and paste.** Text fields have Cut, Copy, Paste and Select All on a right click, and text you've selected has Copy.

## 0.1.1

- An idle window follows desktop color changes right away.

## 0.1.0

- **Rivet Vice, a new app**: open an archive and see what is in it, folder by folder, with
  each thing's size and when it was last changed. Zip, tar of every kind, 7z and more, using
  the archive tools the computer already has.
- **Extract All** takes everything out into a folder you choose. Select some rows and
  **Extract Selected** takes out only those. Nothing already there is written over.
- **Make an archive**: Compress a Folder, or drop files on the window, then choose its name
  and kind (zip, tar.gz, tar.xz, tar.zst or 7z).
- **With no window**: `rivet-vice --extract-here`, `--extract-to FOLDER` and `--compress` do
  the same from a terminal or another program.
